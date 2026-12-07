// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
use serde::{Deserialize, Serialize};
use sprue_sdk::types::{ClaimExtension, TypedUuidForServerRegistrationId};
use std::path::PathBuf;
use thiserror::Error;

pub static DEFAULT_SPRUE_SOCKET: &str = "/run/sprue-agent/agent.sock";

#[derive(Error, Debug, Deserialize, Serialize)]
pub enum SprueError {
    #[error("Sprue service failure: {0}")]
    Failure(String),
    #[error("Server registration is not accepted: {0}")]
    NotAccepted(String),
}

#[tarpc::service]
pub trait SprueService {
    async fn checkin() -> Result<(), SprueError>;
    async fn backup(path: PathBuf) -> Result<String, SprueError>;
    /// Get a token for this server with the given audience. Tokens for sprue
    /// itself are kept inside the agent, so sprue can not be the audience.
    async fn get_token(audience: String) -> Result<String, SprueError>;
    /// Get a token for this server with the given audience. The token will
    /// additionally include claims for the requested extensions.
    async fn get_token_with_extensions(
        audience: String,
        claim_extensions: Vec<ClaimExtension>,
    ) -> Result<String, SprueError>;
    async fn get_registration_id() -> Result<TypedUuidForServerRegistrationId, SprueError>;
    async fn register_server() -> Result<TypedUuidForServerRegistrationId, SprueError>;
}
