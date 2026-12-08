// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// This limit is sized for attestations, which hold a certificate chain
/// and a measurement log and are the largest of the regular request bodies.
pub const DEFAULT_BODY_MAX_BYTES: usize = 256 * 1024;

/// The largest blob that may be streamed in a single upload request.
pub const BLOB_UPLOAD_BODY_MAX_BYTES: usize = 10 * 1024 * 1024;

pub mod blob;
pub mod oidc;
pub mod service;
