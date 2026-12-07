// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use chrono::{Duration, Utc};
use dice_verifier::AttestMock;
use http::{HeaderValue, header::AUTHORIZATION};
use newtype_uuid::{GenericUuid, TypedUuid};
use sprue_api::{context::ApiContext, permissions::ApiPermissions};
use sprue_sdk::{
    Client as SprueClient,
    types::{
        Attestation, ClaimExtension, RegistrationChallenge, ServerRegistration,
        TypedUuidForServerRegistrationId,
    },
};
use std::{
    ops::Add,
    path::{PathBuf, absolute},
};
use uuid::Uuid;
use v_api::{ApiContext as VApiContext, authn::key::RawKey};
use v_model::{
    AccessGroupId, ApiUserInfo,
    schema_ext::MagicLinkMedium as Medium,
    storage::{ApiUserFilter, ListPagination},
};
use vm_attest::{VmInstanceConf, VmInstanceRot};

use super::SeededMagicLink;

#[derive(Debug)]
pub struct MockUser {
    pub client: SprueClient,
    pub email: String,
    pub user: ApiUserInfo<ApiPermissions>,
}

impl MockUser {
    pub async fn create(
        server: &str,
        groups: Vec<TypedUuid<AccessGroupId>>,
        scope: &str,
        magic_link: &SeededMagicLink,
        ctx: &ApiContext,
    ) -> anyhow::Result<MockUser> {
        let http = reqwest::Client::new();
        let client = SprueClient::new_with_client(server, http);

        // Generate a user email
        let email = format!("user-{}@localhost", Uuid::new_v4());

        // Use the context to register the applicant so that we can control
        // the secret that is signed
        let key = RawKey::generate::<8>(&Uuid::new_v4());
        let exchange_secret = hex::encode(key.expose_secret());
        let redirect_uri =
            serde_json::from_str::<Vec<_>>(&format!("[\"{}\"]", magic_link.redirect_uri))?
                .pop()
                .unwrap();

        // Emulate sending a login magic link
        let attempt = ctx
            .v_ctx()
            .magic_link
            .send_login_attempt(
                key,
                ctx.v_ctx().signer(),
                magic_link.client.id,
                &redirect_uri,
                Medium::Email,
                "all",
                scope,
                Utc::now().add(Duration::seconds(60)),
                &email,
            )
            .await?;

        tracing::trace!(?exchange_secret, "Attempt to exchange magic link secret");

        // Emulate accepting the magic link login
        let token = client
            .magic_link_exchange()
            .channel("all")
            .body_map(|body| {
                body.attempt_id(attempt.id.into_untyped_uuid())
                    .recipient(email.clone())
                    .secret(exchange_secret)
            })
            .send()
            .await?
            .into_inner()
            .access_token;

        tracing::info!(?token, "Retrieved access token");

        // Redefine the client now that we have an access token to act on behalf of the user
        let http = reqwest::Client::builder()
            .default_headers(
                [(
                    AUTHORIZATION,
                    HeaderValue::from_str(&format!("Bearer {}", token))?,
                )]
                .into_iter()
                .collect(),
            )
            .build()?;

        let client = SprueClient::new_with_client(server, http);
        let mut filter = ApiUserFilter::default();
        filter.email = Some(vec![email.clone()]);
        tracing::info!(?filter, "Looking up user");
        let user = ctx
            .v_ctx()
            .user
            .list_api_user(
                &ctx.v_ctx().builtin_registration_user(),
                filter,
                &ListPagination::latest(),
            )
            .await?
            .pop()
            .unwrap();

        for group in groups {
            ctx.v_ctx()
                .add_api_user_to_group(
                    &ctx.v_ctx().builtin_registration_user(),
                    &user.user.id,
                    &group,
                )
                .await?;
        }

        // Look up the user again post group membership update
        let user = ctx
            .v_ctx()
            .user
            .get_api_user(&ctx.v_ctx().builtin_registration_user(), &user.user.id)
            .await?;

        Ok(MockUser {
            client,
            email,
            user,
        })
    }
}

#[derive(Debug)]
pub struct MockVm {
    server: String,
    pub conf: VmInstanceConf,
    pub client: SprueClient,
}

impl MockVm {
    pub fn create(server: &str, conf: VmInstanceConf) -> Self {
        Self {
            server: server.to_string(),
            conf: conf.clone(),
            client: SprueClient::new(server).expect("Failed to construct client"),
        }
    }

    pub fn install_token(&mut self, token: &str) {
        let http = reqwest::Client::builder()
            .default_headers(
                [(
                    AUTHORIZATION,
                    HeaderValue::from_str(&format!("Bearer {}", token)).unwrap(),
                )]
                .into_iter()
                .collect(),
            )
            .build()
            .unwrap();

        self.client = SprueClient::new_with_client(&self.server, http);
    }

    pub fn conf(&self) -> &VmInstanceConf {
        &self.conf
    }

    pub fn rot(&self) -> VmInstanceRot {
        let attest = Box::new(
            AttestMock::load(
                absolute(PathBuf::from("test-data/attestation/cert-chain.pem")).unwrap(),
                absolute(PathBuf::from("test-data/attestation/log.bin")).unwrap(),
                absolute(PathBuf::from("test-data/attestation/alias.key")).unwrap(),
            )
            .unwrap(),
        );
        VmInstanceRot::new(attest)
    }

    /// Request a registration challenge for the given service.
    pub async fn challenge(&self, service: &str) -> RegistrationChallenge {
        self.client
            .register_server()
            .service(service.to_string())
            .send()
            .await
            .unwrap()
            .into_inner()
    }

    /// Attest over the nonce of a challenge as this VM.
    pub async fn attest(&self, challenge: &RegistrationChallenge) -> Attestation {
        self.attest_nonce(&challenge.nonce).await
    }

    /// Attest over a hex encoded nonce.
    pub async fn attest_nonce(&self, nonce: &str) -> Attestation {
        let qualifying_data = super::nonce_to_data(nonce);
        self.rot()
            .attest(self.conf(), &qualifying_data)
            .await
            .unwrap()
            .into()
    }

    /// Answer a challenge with an attestation and return the raw response.
    pub async fn prove(
        &self,
        challenge: &RegistrationChallenge,
        attestation: Attestation,
    ) -> Result<ServerRegistration, sprue_sdk::Error<sprue_sdk::types::Error>> {
        self.client
            .prove_registration()
            .challenge(challenge.id.clone())
            .body_map(|body| body.attestation(attestation))
            .send()
            .await
            .map(|response| response.into_inner())
    }

    /// Exchange an attestation for a token and use it for later requests.
    pub async fn authenticate(&mut self, registration: &TypedUuidForServerRegistrationId) {
        let token = self.token(registration, None).await;
        self.install_token(&token);
    }

    /// Exchange an attestation for a token with the given audience.
    pub async fn token(
        &self,
        registration: &TypedUuidForServerRegistrationId,
        audience: Option<&str>,
    ) -> String {
        self.token_with_extensions(registration, audience, Vec::new())
            .await
    }

    /// Request a token that includes the given claim extensions.
    pub async fn token_with_extensions(
        &self,
        registration: &TypedUuidForServerRegistrationId,
        audience: Option<&str>,
        claim_extensions: Vec<ClaimExtension>,
    ) -> String {
        let request = self
            .client
            .register_oidc_token_request()
            .server(registration.clone())
            .body_map(|body| {
                body.audience(audience.map(|audience| audience.try_into().unwrap()))
                    .claim_extensions(claim_extensions)
            })
            .send()
            .await
            .unwrap()
            .into_inner();
        let qualifying_data = super::nonce_to_data(request.nonce.as_ref().unwrap());
        let attestation = self
            .rot()
            .attest(self.conf(), &qualifying_data)
            .await
            .unwrap();
        self.client
            .prove_oidc_token_request()
            .server(registration.clone())
            .body_map(|body| body.attestation(attestation).request(request.id))
            .send()
            .await
            .unwrap()
            .into_inner()
            .token
    }

    /// Run the full registration flow for the given service.
    pub async fn register(&self, service: &str) -> ServerRegistration {
        let challenge = self.challenge(service).await;
        let attestation = self.attest(&challenge).await;
        self.prove(&challenge, attestation).await.unwrap()
    }
}
