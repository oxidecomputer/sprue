// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use serde::{Deserialize, Serialize};
use std::{
    fmt, io,
    path::{Path, PathBuf},
    str::FromStr,
    time::{Duration, Instant},
};
use tarpc::{client, context, tokio_serde::formats::Json};
use thiserror::Error;
use uuid::Uuid;

/// The socket that the agent listens on unless it is told otherwise.
pub static DEFAULT_SPRUE_SOCKET: &str = "/run/sprue-agent/agent.sock";

/// How long a token request may take by default. Handing out a token attests
/// the server, which can take longer than the default RPC deadline allows.
pub const DEFAULT_TOKEN_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Error, Debug, Deserialize, Serialize)]
pub enum SprueError {
    #[error("Sprue service failure: {0}")]
    Failure(String),
    #[error("Server registration is not accepted: {0}")]
    NotAccepted(String),
}

/// An extra claim that a server may ask to have included in its token. The
/// server only chooses which extensions are included, not the values included
/// in the extensions.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimExtension {
    /// Session tags in the format that AWS STS reads from a web identity
    /// token.
    AwsPrincipalTags,
}

impl fmt::Display for ClaimExtension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AwsPrincipalTags => f.write_str("aws_principal_tags"),
        }
    }
}

#[derive(Debug, Error)]
#[error("Unknown claim extension {0}")]
pub struct UnknownClaimExtension(String);

impl FromStr for ClaimExtension {
    type Err = UnknownClaimExtension;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "aws_principal_tags" => Ok(Self::AwsPrincipalTags),
            other => Err(UnknownClaimExtension(other.to_string())),
        }
    }
}

#[tarpc::service]
pub trait SprueService {
    async fn checkin() -> Result<(), SprueError>;
    async fn backup(path: PathBuf) -> Result<String, SprueError>;
    /// Get a token for this server with the given audience. Tokens for sprue
    /// itself are kept inside the agent, so sprue can not be the audience.
    async fn get_token(audience: String) -> Result<String, SprueError>;
    /// Get a token for this server with the given audience that and the
    /// requested extensions.
    async fn get_token_with_extensions(
        audience: String,
        claim_extensions: Vec<ClaimExtension>,
    ) -> Result<String, SprueError>;
    async fn get_registration_id() -> Result<Uuid, SprueError>;
    async fn register_server() -> Result<Uuid, SprueError>;
}

#[derive(Debug, Error)]
pub enum SprueAgentError {
    #[error("Failed to connect to the sprue agent")]
    Connect(#[source] io::Error),
    #[error("Failed to call the sprue agent")]
    Rpc(#[from] client::RpcError),
    #[error(transparent)]
    Agent(#[from] SprueError),
}

/// Connect to the agent listening on the given socket.
pub async fn connect(socket: &Path) -> Result<SprueServiceClient, SprueAgentError> {
    let transport = tarpc::serde_transport::unix::connect(socket, Json::default)
        .await
        .map_err(SprueAgentError::Connect)?;
    Ok(SprueServiceClient::new(client::Config::default(), transport).spawn())
}

/// A handle to the local sprue agent. A new connection is made for every
/// request, so the handle keeps working when the agent restarts.
#[derive(Debug, Clone)]
pub struct SprueAgent {
    socket: PathBuf,
    timeout: Duration,
}

impl Default for SprueAgent {
    fn default() -> Self {
        Self::new(PathBuf::from(DEFAULT_SPRUE_SOCKET))
    }
}

impl SprueAgent {
    pub fn new(socket: PathBuf) -> Self {
        Self {
            socket,
            timeout: DEFAULT_TOKEN_TIMEOUT,
        }
    }

    /// Set how long a token request may take before it is abandoned.
    pub fn with_timeout(self, timeout: Duration) -> Self {
        Self { timeout, ..self }
    }

    /// Request a token for this server with the given audience.
    pub async fn token(&self, audience: &str) -> Result<String, SprueAgentError> {
        self.token_with_extensions(audience, &[]).await
    }

    /// Request a token for this server with the given audience that also
    /// carries the given claim extensions. A request without extensions uses
    /// the original method, so it also works against older agents.
    pub async fn token_with_extensions(
        &self,
        audience: &str,
        claim_extensions: &[ClaimExtension],
    ) -> Result<String, SprueAgentError> {
        let agent = connect(&self.socket).await?;
        let mut context = context::current();
        context.deadline = Instant::now() + self.timeout;

        let token = match claim_extensions.is_empty() {
            true => agent.get_token(context, audience.to_string()).await,
            false => {
                agent
                    .get_token_with_extensions(
                        context,
                        audience.to_string(),
                        claim_extensions.to_vec(),
                    )
                    .await
            }
        }??;
        Ok(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claim_extensions_use_the_names_that_sprue_uses() {
        let extension = ClaimExtension::AwsPrincipalTags;
        assert_eq!(
            serde_json::to_string(&extension).unwrap(),
            "\"aws_principal_tags\""
        );
        assert_eq!(
            extension.to_string().parse::<ClaimExtension>().unwrap(),
            extension
        );
        assert!("custom_tags".parse::<ClaimExtension>().is_err());
    }
}
