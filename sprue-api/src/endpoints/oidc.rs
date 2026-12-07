// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use dropshot::{HttpError, HttpResponseOk, Path, RequestContext, TypedBody, endpoint};
use newtype_uuid::TypedUuid;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sprue_model::{ClaimExtension, ServerRegistrationState, TokenRequest, TokenRequestId};
use v_api::ApiContext as VApiContext;

use crate::{
    context::ApiContext,
    endpoints::service::ServerPath,
    schema::{Attestation, Audience},
};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OidcTokenRequestBody {
    /// The audience of the issued token. The token is issued for sprue itself
    /// when no audience is requested.
    audience: Option<Audience>,
    /// The extra claims to include in the issued token
    #[serde(default)]
    claim_extensions: Vec<ClaimExtension>,
}

/// Register a request for a server OIDC token.
///
/// The server will be issued a challenge that it must sign and return to prove its identity.
/// The server may request any audience for the token. Without one the token is issued for
/// sprue itself. The server may also opt in to extra claims that third parties require, such as
/// AWS session tags.
#[endpoint {
    method = POST,
    path = "/server/{server}/oidc/token",
}]
pub async fn register_oidc_token_request(
    rqctx: RequestContext<ApiContext>,
    path: Path<ServerPath>,
    body: TypedBody<OidcTokenRequestBody>,
) -> Result<HttpResponseOk<TokenRequest>, HttpError> {
    let ctx = rqctx.context();
    let path = path.into_inner();
    let body = body.into_inner();
    let server = ctx
        .service
        .get_server(ctx.system_caller(), path.server)
        .await?;
    let nonce = ctx.server_identity.generate_nonce()?;

    let token_request = ctx
        .oidc
        .register_token_request(server, nonce, body.audience, body.claim_extensions.into())
        .await?;
    Ok(HttpResponseOk(token_request))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OidcProveBody {
    request: TypedUuid<TokenRequestId>,
    attestation: Attestation,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct OidcServerToken {
    token: String,
}

/// Complete a server OIDC token request
///
/// Server must provide an attestation that proves the server's identity along with the challenge
/// that was issued in the initial request. The token carries the audience that was recorded
/// when the request was registered.
#[endpoint {
    method = POST,
    path = "/server/{server}/oidc/token/prove",
}]
pub async fn prove_oidc_token_request(
    rqctx: RequestContext<ApiContext>,
    path: Path<ServerPath>,
    body: TypedBody<OidcProveBody>,
) -> Result<HttpResponseOk<OidcServerToken>, HttpError> {
    let ctx = rqctx.context();
    let path = path.into_inner();
    let body = body.into_inner();
    let server = ctx
        .service
        .get_server(ctx.system_caller(), path.server)
        .await?;

    if server.state == ServerRegistrationState::Accepted {
        let attestation = body.attestation.into_inner();
        let service = ctx
            .service
            .get_service(ctx.system_caller(), server.service_id)
            .await?;
        let token_request = ctx.oidc.get_token_request(server.id, body.request).await?;

        // Verify the attestation and learn which instance produced it
        let instance = ctx
            .server_identity
            .verify_instance_attestation(
                token_request.nonce.as_deref().ok_or_else(|| {
                    HttpError::for_bad_request(
                        None,
                        "Request is not in a state that can be proven".to_string(),
                    )
                })?,
                &attestation,
            )
            .await
            .map_err(|err| {
                tracing::info!(?err, "Failed to verify attestation");
                HttpError::for_bad_request(None, "Invalid attestation".to_string())
            })?;

        // Claims are only issued when the attested instance is the instance
        // that holds this registration.
        let claims = match instance.instance_id() == server.instance_id {
            true => Ok(ctx
                .oidc
                .generate_claims(&server, &service, token_request)
                .await?),
            false => {
                tracing::info!(
                    attested = ?instance.instance_id(),
                    registered = ?server.instance_id,
                    "Attested instance does not hold this registration"
                );
                Err(HttpError::for_bad_request(
                    None,
                    "Invalid attestation".to_string(),
                ))
            }
        }?;
        let token = ctx.v_ctx().sign_jwt(&claims).await.map_err(|err| {
            tracing::error!(?err, "Unable to sign claims");
            HttpError::for_internal_error("Failed to sign claims".to_string())
        })?;

        Ok(HttpResponseOk(OidcServerToken { token }))
    } else {
        Err(HttpError::for_bad_request(
            None,
            "Server is not active".to_string(),
        ))
    }
}
