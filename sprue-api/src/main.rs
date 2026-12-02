// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use anyhow::{Context as _, anyhow};
use clap::Parser;
use dropshot::semver::Version;
use newtype_uuid::TypedUuid;
use rustls::crypto;
use secrecy::ExposeSecret;
use slog::Drain;
use sprue_api::{ServerConfig, context::policy::PolicyEngine, describe};
use std::{
    fs::File,
    path::{Path, PathBuf},
};
use tap::TapFallible;
use tracing_appender::non_blocking::{NonBlocking, WorkerGuard};
use tracing_slog::TracingSlogDrain;
use tracing_subscriber::{EnvFilter, Layer, layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;
use v_api::config::{ServerLogFormat, SpecConfig};
use v_api_telemetry::opentelemetry::VApiOpenTelemetryLayers;

#[derive(Parser, Debug)]
pub struct ServerCli {
    #[clap(long, short)]
    pub config: Option<String>,
    #[clap(subcommand)]
    pub command: ServerCommand,
}

#[derive(Parser, Debug, Clone)]
pub enum ServerCommand {
    /// Regenerate the OpenAPI schema file
    Describe,
    /// Apply database migrations
    Migrate,
    /// Run the api server
    Run,
    /// Validate the currently located configuration file and registration policy
    Validate,
    /// Print the version
    Version,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("Installed default crypto provider");

    let args = ServerCli::parse();

    match args.command {
        ServerCommand::Describe => {
            let config = ServerConfig::new(args.config.map(|path| vec![path]))?;
            if let Some(spec) = config.spec {
                describe_server(spec).await?;
            } else {
                eprintln!("Spec configuration must be defined to use the describe command")
            }
        }
        ServerCommand::Migrate => {
            let config = ServerConfig::new(args.config.map(|path| vec![path]))?;
            sprue_model::migration::run_migrations(
                config
                    .database_url
                    .resolve(config.param_base_path.as_deref())?
                    .expose_secret(),
            )
            .await?;
            println!("Migrations completed successfully");
        }
        ServerCommand::Run => {
            let node_id = Uuid::new_v4();
            let config = ServerConfig::new(args.config.map(|path| vec![path]))?;
            run_server(config, node_id).await?;
        }
        ServerCommand::Validate => {
            let config = ServerConfig::new(args.config.map(|path| vec![path]))
                .context("Failed to load settings file")?;

            // Loading the settings only proves they deserialize. The auto
            // registration policy is read and checked against the bundled
            // schema here so that a broken policy is reported now rather than
            // at startup.
            match &config.auto_registration_policy {
                Some(policy_config) => {
                    let policy_text = policy_config
                        .policy
                        .resolve(config.param_base_path.as_deref())
                        .context("Failed to read auto registration policy")?;

                    PolicyEngine::new(policy_text.expose_secret())
                        .map_err(|err| anyhow!("Auto registration policy is invalid: {}", err))?;

                    println!("Loaded settings and auto registration policy successfully");
                }
                None => println!(
                    "Loaded settings successfully (no auto registration policy configured)"
                ),
            }
        }
        ServerCommand::Version => {
            println!("{}", env!("CARGO_PKG_VERSION"));
        }
    }

    Ok(())
}

pub fn register_logger(
    log_format: &ServerLogFormat,
    log_directory: Option<&Path>,
    telemetry_server: Option<&str>,
) -> anyhow::Result<WorkerGuard> {
    let (writer, guard) = if let Some(log_directory) = log_directory {
        let file_appender = tracing_appender::rolling::daily(log_directory, "service-store.log");
        tracing_appender::non_blocking(file_appender)
    } else {
        NonBlocking::new(std::io::stdout())
    };

    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_file(false)
        .with_line_number(false)
        .with_writer(writer);
    let fmt_layer = match log_format {
        ServerLogFormat::Json => fmt_layer.json().boxed(),
        ServerLogFormat::Pretty => fmt_layer.pretty().boxed(),
    };

    let (log_layer, trace_layer) = match telemetry_server {
        Some(endpoint) => {
            let telemetry = VApiOpenTelemetryLayers::new("sprue", endpoint)
                .with_version(env!("CARGO_PKG_VERSION"));
            (Some(telemetry.log_layer()?), Some(telemetry.trace_layer()?))
        }
        None => (None, None),
    };

    tracing_subscriber::registry()
        .with(EnvFilter::from_default_env())
        .with(fmt_layer)
        .with(log_layer)
        .with(trace_layer)
        .init();

    tracing::info!("Initialized logger");

    Ok(guard)
}

async fn describe_server(config: SpecConfig) -> Result<(), dropshot::semver::Error> {
    let api = describe();
    // Create the API schema.
    let mut api_definition =
        &mut api.openapi(config.title, Version::parse(env!("CARGO_PKG_VERSION"))?);
    api_definition = api_definition
        .description(config.description)
        .contact_url(config.contact_url)
        .contact_email(config.contact_email);

    let mut buffer = File::create(&config.output_path).unwrap();
    api_definition.write(&mut buffer).unwrap();
    println!(
        "API spec written to {}",
        config.output_path.to_string_lossy()
    );

    Ok(())
}

async fn run_server(config: ServerConfig, node_id: Uuid) -> anyhow::Result<()> {
    let params_base_path = std::env::var("PARAMS_BASE_PATH").map(PathBuf::from).ok();

    let telemetry_server = config
        .telemetry_server
        .as_ref()
        .map(|server| {
            server
                .resolve(params_base_path.as_deref())
                .map(|server| server.expose_secret().to_string())
        })
        .transpose()?;
    let _log_guard = register_logger(
        &config.log_format,
        config.log_directory.as_deref(),
        telemetry_server.as_deref(),
    )?;

    // Construct a shim to pipe slog logs into the global tracing logger
    let slog_logger = {
        let level_drain = slog::LevelFilter(TracingSlogDrain, slog::Level::Debug).fuse();
        let async_drain = slog_async::Async::new(level_drain).build().fuse();
        slog::Logger::root(async_drain, slog::o!("node" => node_id.to_string()))
    };

    sprue_api::run_server(TypedUuid::new_v4(), config, params_base_path, slog_logger)
        .await
        .tap_err(|err| {
            tracing::error!(?err, "Server exited unexpectedly");
        })?;

    Ok(())
}
