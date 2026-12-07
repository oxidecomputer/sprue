// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use anyhow::anyhow;
use sprue_sdk::{
    Client,
    types::{Audience, ClaimExtension as SdkClaimExtension, TypedUuidForServerRegistrationId},
};
use sprue_svc::ClaimExtension;
use vm_attest::QualifyingData;

use crate::{oidc::validate_jwt, platform::Platform};

pub struct TokenRequest<'a> {
    pub client: &'a Client,
    pub registration_id: TypedUuidForServerRegistrationId,
    pub platform: &'a dyn Platform,
    pub issuer: &'a str,
    /// The audience of the token. The token is issued for sprue itself when
    /// this is None.
    pub audience: Option<&'a Audience>,
    /// The extra claims that sprue should include in the token.
    pub claim_extensions: &'a [ClaimExtension],
}

/// Convert an extension from the agent RPC into the matching extension of the
/// sprue API.
fn sdk_extension(extension: ClaimExtension) -> SdkClaimExtension {
    match extension {
        ClaimExtension::AwsPrincipalTags => SdkClaimExtension::AwsPrincipalTags,
    }
}

pub async fn get_token<'a>(request: TokenRequest<'a>) -> anyhow::Result<String> {
    let TokenRequest {
        client,
        registration_id,
        platform,
        issuer,
        audience,
        claim_extensions,
    } = request;

    // Send our id to the server to register a token flow and receive back a nonce to prove
    // ownership of this challenge
    let response = client
        .register_oidc_token_request()
        .server(registration_id.clone())
        .body_map(|body| {
            body.audience(audience.cloned()).claim_extensions(
                claim_extensions
                    .iter()
                    .map(|extension| sdk_extension(*extension))
                    .collect::<Vec<_>>(),
            )
        })
        .send()
        .await?
        .into_inner();

    let nonce = response.nonce.as_ref().ok_or_else(|| {
        tracing::error!("Token request did not return a challenge nonce");
        anyhow!("No nonce returned")
    })?;
    let bytes: [u8; 32] = hex::decode(nonce)?.try_into().map_err(|v: Vec<u8>| {
        tracing::error!(len = v.len(), "Expected 32 byte nonce");
        anyhow!("Expected 32 byte nonce, got {}", v.len())
    })?;
    let attestation = platform
        .attest(&QualifyingData::from(bytes))
        .map_err(|err| {
            tracing::error!(?err, "Failed to construct attestation");
            err
        })?;

    // Send the attestation back to the server to complete the challenge. The server will
    // verify that the id of the vm in the attestation matches the id of the vm we sent.
    let token_response = client
        .prove_oidc_token_request()
        .server(registration_id)
        .body_map(|body| body.request(response.id).attestation(attestation))
        .send()
        .await
        .map_err(|err| {
            tracing::error!(?err, "Failed to exchange attestation for token");
            err
        })?;

    let token = token_response.into_inner().token;

    // Fetch the JWKS from the server to validate the token
    let jwks_response = client.jwks_json().send().await.map_err(|err| {
        tracing::error!(?err, "Failed to retrieve JWKS to validate token");
        err
    })?;
    let jwks = jwks_response.into_inner();

    // Validate the JWT against the JWKS
    let expected = audience.map(|audience| audience.as_str()).unwrap_or(issuer);
    validate_jwt(issuer, expected, &token, &jwks).map_err(|err| {
        tracing::error!(?err, "Failed to validate token against JWKS");
        err
    })?;

    Ok(token.to_string())
}
