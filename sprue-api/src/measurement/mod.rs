// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use dice_verifier::{Corim, CorimError, ReferenceMeasurements, ReferenceMeasurementsError};
use futures::{
    TryStreamExt,
    stream::{self, StreamExt},
};
use slog::Logger;
use std::{
    io::{self, BufReader, Read, Seek, Write},
    path::Path,
};
use thiserror::Error;
use tracing::instrument;
use tufaceous::{ExpirationEnforcement, Repository, RepositoryLoader};
use tufaceous_artifact::{Artifact, KnownArtifactTags};
use zip::ZipArchive;

use crate::config::SystemRelease;

#[derive(Debug, Error)]
pub enum MeasurementError {
    #[error("existing archive is corrupt")]
    ArchiveCorrput(io::Error),
    #[error("downloaded release checksum mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch { expected: String, actual: String },
    #[error("failed to download release")]
    Download(reqwest::Error),
    #[error("failed to load release repository")]
    LoadRepository(tufaceous::error::Error),
    #[error("release repository does not contain a root role")]
    MissingRoot,
    #[error("failed to open archive")]
    OpenArchive(zip::result::ZipError),
    #[error("failed to parse measurement corpus")]
    ParseCorim(CorimError),
    #[error("failed to read measurement corpus")]
    ReadCorpus(tufaceous::error::Error),
    #[error("failed to read archive entry")]
    ReadEntry(io::Error),
    #[error("failed to parse reference measurements")]
    ReferenceMeasurements(ReferenceMeasurementsError),
    #[error("failed to store release")]
    Storage(io::Error),
}

async fn download_release(
    release: &SystemRelease,
    release_path: &Path,
) -> Result<(), MeasurementError> {
    tracing::trace!(?release, "Downloading release repository");
    let mut response = reqwest::Client::new()
        .get(&release.url)
        .send()
        .await
        .map_err(MeasurementError::Download)?;

    let total_size = response.content_length();
    tracing::trace!(?total_size, "Computed release size");

    // Stream the (potentially multi-gigabyte) body straight to disk rather than
    // buffering it in memory. It is later read back from disk.
    let mut file = std::fs::File::create(release_path).map_err(MeasurementError::Storage)?;
    let mut downloaded = 0u64;
    // Tracks the next 10% milestone (10, 20, ..., 100) we still need to log.
    let mut next_milestone = 10u64;

    while let Some(chunk) = response.chunk().await.map_err(MeasurementError::Download)? {
        file.write_all(&chunk).map_err(MeasurementError::Storage)?;
        downloaded += chunk.len() as u64;

        if let Some(total_size) = total_size.filter(|size| *size > 0) {
            let percent = downloaded * 100 / total_size;
            while percent >= next_milestone && next_milestone <= 100 {
                tracing::trace!(
                    percent = next_milestone,
                    downloaded,
                    total = total_size,
                    "Downloading release repository"
                );
                next_milestone += 10;
            }
        }
    }

    file.flush().map_err(MeasurementError::Storage)?;
    Ok(())
}

/// Read the newest root role stored in a release archive. Omicron releases do
/// not yet have an external trust root. We instead rely on release checksums
/// to ensure our on disk copy is the same as what we expect. We use the
/// internaly stored root both to verify consistency, but also as a structural
/// bit for once we have actual external roots.
fn repository_root<R: Read + Seek>(reader: R) -> Result<Vec<u8>, MeasurementError> {
    let mut archive = ZipArchive::new(reader).map_err(MeasurementError::OpenArchive)?;
    let name = archive
        .file_names()
        .filter_map(Result::ok)
        .filter_map(|name| {
            name.strip_prefix("repo/metadata/")
                .and_then(|name| name.strip_suffix(".root.json"))
                .and_then(|version| version.parse::<u64>().ok())
                .map(|version| (version, name.to_string()))
        })
        .max_by_key(|(version, _)| *version)
        .map(|(_, name)| name)
        .ok_or(MeasurementError::MissingRoot)?;

    let mut root = Vec::new();
    archive
        .by_name(&name)
        .map_err(MeasurementError::OpenArchive)?
        .read_to_end(&mut root)
        .map_err(MeasurementError::ReadEntry)?;
    Ok(root)
}

/// Build a loader for a release repository that trusts the given root. Old
/// releases are pinned on purpose, so expired metadata is still accepted.
fn release_loader(root: Vec<u8>) -> RepositoryLoader {
    RepositoryLoader::new()
        .trust_root(root)
        .expiration_enforcement(ExpirationEnforcement::Unsafe)
        .v1_compatibility(true)
}

/// Read and parse every measurement corpus in a loaded release repository.
async fn extract_corim(repo: &Repository) -> Result<Vec<Corim>, MeasurementError> {
    let corpora = repo
        .artifacts()
        .get_all(&KnownArtifactTags::MeasurementCorpus);
    tracing::trace!(count = corpora.len(), "Extracting measurement corpora");

    stream::iter(corpora)
        .then(|artifact| read_corim(repo, artifact))
        .try_collect()
        .await
}

async fn read_corim(repo: &Repository, artifact: &Artifact) -> Result<Corim, MeasurementError> {
    let data = repo
        .read_artifact(artifact)
        .await
        .map_err(MeasurementError::ReadCorpus)?
        .try_fold(Vec::new(), |mut data, chunk| async move {
            data.extend_from_slice(&chunk);
            Ok(data)
        })
        .await
        .map_err(MeasurementError::ReadCorpus)?;
    Corim::from_bytes(&data).map_err(MeasurementError::ParseCorim)
}

/// Computes the SHA-256 of the archive at `path` by streaming it through a
/// fixed-size buffer, so memory stays bounded regardless of archive size.
///
/// Hashing several gigabytes is CPU- and I/O-bound, so it runs on a blocking
/// thread to avoid stalling the async runtime.
async fn checksum_release(path: &Path) -> Result<String, MeasurementError> {
    let path = path.to_owned();
    tokio::task::spawn_blocking(move || {
        use sha2::{Digest, Sha256};
        let mut reader =
            BufReader::new(std::fs::File::open(&path).map_err(MeasurementError::ArchiveCorrput)?);
        let mut hasher = Sha256::new();
        // sha2 0.11 no longer implements io::Write
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(MeasurementError::ArchiveCorrput)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        Ok(hex::encode(hasher.finalize()))
    })
    .await
    .expect("checksum task should not panic")
}

#[instrument(skip_all, fields(version = release.version, checksum = release.checksum))]
async fn fetch_release(
    release: &SystemRelease,
    release_path: &Path,
) -> Result<std::fs::File, MeasurementError> {
    let valid = if std::fs::File::open(release_path).is_ok() {
        tracing::trace!("Found existing repository");
        tracing::info!("Testing checksum on repository");

        let checksum = checksum_release(release_path).await?;
        if checksum != release.checksum {
            tracing::warn!(
                "Release checksum mismatch: expected {}, got {}. Redownload will be triggered.",
                release.checksum,
                checksum
            );
            false
        } else {
            tracing::info!("Release checksum is valid");
            true
        }
    } else {
        tracing::info!(
            ?release,
            "Repository file for release not found. Download will be triggered."
        );
        false
    };

    if !valid {
        download_release(release, release_path).await?;
        let checksum = checksum_release(release_path).await?;
        if checksum != release.checksum {
            return Err(MeasurementError::ChecksumMismatch {
                expected: release.checksum.clone(),
                actual: checksum,
            });
        }
    }

    std::fs::File::open(release_path).map_err(MeasurementError::Storage)
}

async fn parse_release(
    release: &SystemRelease,
    release_path: &Path,
    log: &Logger,
) -> Result<Vec<Corim>, MeasurementError> {
    let file = fetch_release(release, release_path).await?;
    let root = {
        let file = file.try_clone().map_err(MeasurementError::Storage)?;
        tokio::task::spawn_blocking(move || repository_root(BufReader::new(file)))
            .await
            .expect("root reading task should not panic")?
    };
    let repo = release_loader(root)
        .load_zip_file(file, None, log)
        .await
        .map_err(MeasurementError::LoadRepository)?;
    extract_corim(&repo).await
}

async fn fetch_and_parse(
    release: &SystemRelease,
    release_storage: &Path,
    log: &Logger,
) -> Result<Vec<Corim>, MeasurementError> {
    let release_path = release_storage.join(&release.version);
    parse_release(release, &release_path, log).await
}

pub async fn fetch_measurements(
    releases: &[SystemRelease],
    release_storage: &Path,
    log: &Logger,
) -> Result<ReferenceMeasurements, MeasurementError> {
    // Releases are loaded one at a time. Loading a v1 release unpacks large
    // artifacts into temporary files, so loading serially keeps the disk
    // space in use to a single release.
    let measurements = stream::iter(releases)
        .then(|release| fetch_and_parse(release, release_storage, log))
        .try_fold(Vec::new(), |mut measurements, corims| async move {
            measurements.extend(corims);
            Ok(measurements)
        })
        .await?;

    tracing::trace!(
        count = measurements.len(),
        "Retrieved reference measurements"
    );
    TryFrom::<&[Corim]>::try_from(&measurements).map_err(MeasurementError::ReferenceMeasurements)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const V1_RELEASE: &[u8] = include_bytes!("../../test-data/release/tufaceous-v1.zip");
    const V2_RELEASE: &[u8] = include_bytes!("../../test-data/release/tufaceous-v2.zip");

    fn log() -> Logger {
        Logger::root(slog::Discard, slog::o!())
    }

    async fn load(archive: &'static [u8]) -> Repository {
        let root = repository_root(Cursor::new(archive)).expect("Read root");
        release_loader(root)
            .load_zip_buffer(archive, &log())
            .await
            .expect("Loaded repository")
    }

    fn ids(measurements: &[Corim]) -> Vec<&str> {
        measurements.iter().map(|c| c.id.as_str()).collect()
    }

    /// The fixture is a real repository built by `tufaceous assemble` at
    /// tufaceous commit a7d440f, which is the last v1 release of the format. It
    /// holds the `corim-all-sp-v1.0.55.cbor` corpus from the tufaceous test
    /// data, named the way release tooling names a staging corpus.
    #[tokio::test]
    async fn extracts_corpora_from_a_v1_repository() {
        let measurements = extract_corim(&load(V1_RELEASE).await)
            .await
            .expect("Extracted measurements");
        assert_eq!(ids(&measurements), vec!["corim-all-sp-v1.0.55"]);
    }

    /// The fixture is a real repository built by `tufaceous build` at
    /// tufaceous commit b77fe3e with the same corpus as the v1 fixture.
    #[tokio::test]
    async fn extracts_corpora_from_a_v2_repository() {
        let measurements = extract_corim(&load(V2_RELEASE).await)
            .await
            .expect("Extracted measurements");
        assert_eq!(ids(&measurements), vec!["corim-all-sp-v1.0.55"]);
    }

    #[test]
    fn reads_the_newest_root() {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in [
            ("repo/metadata/1.root.json", "one"),
            ("repo/metadata/3.root.json", "three"),
            ("repo/metadata/2.root.json", "two"),
            ("repo/metadata/timestamp.json", "timestamp"),
        ] {
            writer
                .start_file(name, zip::write::SimpleFileOptions::default())
                .expect("Started archive entry");
            writer
                .write_all(data.as_bytes())
                .expect("Wrote archive entry");
        }
        let archive = writer.finish().expect("Finished archive");

        assert_eq!(repository_root(archive).expect("Read root"), b"three");
    }

    #[test]
    fn errors_when_the_root_is_absent() {
        let archive = zip::ZipWriter::new(Cursor::new(Vec::new()))
            .finish()
            .expect("Finished archive");

        assert!(matches!(
            repository_root(archive),
            Err(MeasurementError::MissingRoot)
        ));
    }
}
