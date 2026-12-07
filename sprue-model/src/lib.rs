// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

use chrono::{DateTime, Utc};
use newtype_uuid::{GenericUuid, TypedUuid, TypedUuidKind, TypedUuidTag};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use thiserror::Error;

use crate::db::{
    BlobModel, DeploymentModel, HealthCheckModel, IdempotentRequestModel,
    RegistrationChallengeModel, ServerRegistrationModel, ServiceModel, TokenRequestModel,
};

pub mod db;
pub mod migration;
pub mod storage;
#[cfg(feature = "test-util")]
pub mod test_util;

/// Implements sqlx `Type`, `Encode`, and `Decode` for a type stored as JSONB
/// in PostgreSQL. The type must implement `Serialize` and `Deserialize`.
macro_rules! impl_sqlx_jsonb {
    ($ty:ty) => {
        impl sqlx::Type<sqlx::Postgres> for $ty {
            fn type_info() -> sqlx::postgres::PgTypeInfo {
                sqlx::postgres::PgTypeInfo::with_name("jsonb")
            }
        }

        impl<'q> sqlx::Encode<'q, sqlx::Postgres> for $ty {
            fn encode_by_ref(
                &self,
                buf: &mut sqlx::postgres::PgArgumentBuffer,
            ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
                sqlx::Encode::<sqlx::Postgres>::encode_by_ref(&sqlx::types::Json(self), buf)
            }
        }

        impl<'r> sqlx::Decode<'r, sqlx::Postgres> for $ty {
            fn decode(
                value: sqlx::postgres::PgValueRef<'r>,
            ) -> Result<Self, sqlx::error::BoxDynError> {
                let sqlx::types::Json(inner) =
                    <sqlx::types::Json<Self> as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
                Ok(inner)
            }
        }
    };
}

#[derive(JsonSchema)]
pub enum ServiceId {}
impl TypedUuidKind for ServiceId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("service");
        TAG
    }
}

/// A service identifier that can be either a UUID or a name.
///
/// When deserializing from a string (e.g. a URL path segment), the value is
/// first parsed as a UUID. If that fails it is treated as a service name.
/// This allows API callers to use either form interchangeably.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceIdentifier {
    Id(TypedUuid<ServiceId>),
    Name(String),
}

impl fmt::Display for ServiceIdentifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceIdentifier::Id(id) => write!(f, "{}", id),
            ServiceIdentifier::Name(name) => write!(f, "{}", name),
        }
    }
}

impl<'de> Deserialize<'de> for ServiceIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        if let Ok(uuid) = s.parse::<uuid::Uuid>() {
            Ok(ServiceIdentifier::Id(TypedUuid::from_untyped_uuid(uuid)))
        } else {
            Ok(ServiceIdentifier::Name(s))
        }
    }
}

impl Serialize for ServiceIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            ServiceIdentifier::Id(id) => serializer.serialize_str(&id.to_string()),
            ServiceIdentifier::Name(name) => serializer.serialize_str(name),
        }
    }
}

impl JsonSchema for ServiceIdentifier {
    fn schema_name() -> String {
        "ServiceIdentifier".to_string()
    }

    fn json_schema(generator: &mut schemars::r#gen::SchemaGenerator) -> schemars::schema::Schema {
        String::json_schema(generator)
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Service {
    pub id: TypedUuid<ServiceId>,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

impl From<ServiceModel> for Service {
    fn from(model: ServiceModel) -> Self {
        Self {
            id: model.id,
            name: model.name,
            created_at: model.created_at,
        }
    }
}

#[derive(JsonSchema)]
pub enum DeploymentId {}
impl TypedUuidKind for DeploymentId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("deployment");
        TAG
    }
}

#[derive(JsonSchema)]
pub enum ProjectId {}
impl TypedUuidKind for ProjectId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("project");
        TAG
    }
}

#[derive(JsonSchema)]
pub enum SiloId {}
impl TypedUuidKind for SiloId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("silo");
        TAG
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Deployment {
    pub id: TypedUuid<DeploymentId>,
    pub service_id: TypedUuid<ServiceId>,
    pub project_id: TypedUuid<ProjectId>,
    pub silo_id: TypedUuid<SiloId>,
    pub created_at: DateTime<Utc>,
}

impl From<DeploymentModel> for Deployment {
    fn from(model: DeploymentModel) -> Self {
        Self {
            id: model.id,
            service_id: model.service_id,
            project_id: model.project_id,
            silo_id: model.silo_id,
            created_at: model.created_at,
        }
    }
}

#[derive(JsonSchema)]
pub enum ServerRegistrationId {}
impl TypedUuidKind for ServerRegistrationId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("server_registration");
        TAG
    }
}

#[derive(JsonSchema)]
pub enum ServerRegistrationInstanceId {}
impl TypedUuidKind for ServerRegistrationInstanceId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("server_registration_instance");
        TAG
    }
}

#[derive(JsonSchema)]
pub enum TokenRequestId {}
impl TypedUuidKind for TokenRequestId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("token_request");
        TAG
    }
}

#[derive(JsonSchema)]
pub enum RegistrationChallengeId {}
impl TypedUuidKind for RegistrationChallengeId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("registration_challenge");
        TAG
    }
}

/// A challenge issued to a VM that wants to join a service.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RegistrationChallenge {
    pub id: TypedUuid<RegistrationChallengeId>,
    pub service_id: TypedUuid<ServiceId>,
    pub nonce: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl From<RegistrationChallengeModel> for RegistrationChallenge {
    fn from(model: RegistrationChallengeModel) -> Self {
        Self {
            id: model.id,
            service_id: model.service_id,
            nonce: model.nonce,
            expires_at: model.expires_at,
            created_at: model.created_at,
        }
    }
}

/// The lifecycle of a server registration.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum ServerRegistrationState {
    // Deprecated: Registrations are split from challenges so a server is not
    // registered until it has proven itself via a challenge.
    Pending,
    Proven,
    Accepted,
    Rejected,
    Terminated,
    Expired,
}

impl_sqlx_jsonb!(ServerRegistrationState);

#[derive(Debug, Error)]
#[error("invalid state transition")]
pub struct InvalidStateTransition {
    pub from: ServerRegistrationState,
    pub to: ServerRegistrationState,
}

impl ServerRegistrationState {
    pub fn accept(&self) -> Result<Self, InvalidStateTransition> {
        match self {
            Self::Pending => Err(InvalidStateTransition {
                from: *self,
                to: Self::Accepted,
            }),
            Self::Proven => Ok(Self::Accepted),
            Self::Accepted => Err(InvalidStateTransition {
                from: *self,
                to: Self::Accepted,
            }),
            Self::Rejected => Err(InvalidStateTransition {
                from: *self,
                to: Self::Accepted,
            }),
            Self::Terminated => Err(InvalidStateTransition {
                from: *self,
                to: Self::Accepted,
            }),
            Self::Expired => Err(InvalidStateTransition {
                from: *self,
                to: Self::Accepted,
            }),
        }
    }
    pub fn reject(&self) -> Result<Self, InvalidStateTransition> {
        match self {
            Self::Pending => Ok(Self::Rejected),
            Self::Proven => Ok(Self::Rejected),
            Self::Accepted => Err(InvalidStateTransition {
                from: *self,
                to: Self::Rejected,
            }),
            Self::Rejected => Err(InvalidStateTransition {
                from: *self,
                to: Self::Rejected,
            }),
            Self::Terminated => Err(InvalidStateTransition {
                from: *self,
                to: Self::Rejected,
            }),
            Self::Expired => Err(InvalidStateTransition {
                from: *self,
                to: Self::Rejected,
            }),
        }
    }
    pub fn terminate(&self) -> Result<Self, InvalidStateTransition> {
        match self {
            Self::Pending => Ok(Self::Terminated),
            Self::Proven => Ok(Self::Terminated),
            Self::Accepted => Ok(Self::Terminated),
            Self::Rejected => Ok(Self::Terminated),
            Self::Terminated => Err(InvalidStateTransition {
                from: *self,
                to: Self::Terminated,
            }),
            Self::Expired => Ok(Self::Terminated),
        }
    }
    pub fn expire(&self) -> Result<Self, InvalidStateTransition> {
        match self {
            Self::Pending => Ok(Self::Expired),
            Self::Proven => Err(InvalidStateTransition {
                from: *self,
                to: Self::Expired,
            }),
            Self::Accepted => Err(InvalidStateTransition {
                from: *self,
                to: Self::Expired,
            }),
            Self::Rejected => Err(InvalidStateTransition {
                from: *self,
                to: Self::Expired,
            }),
            Self::Terminated => Err(InvalidStateTransition {
                from: *self,
                to: Self::Expired,
            }),
            Self::Expired => Err(InvalidStateTransition {
                from: *self,
                to: Self::Expired,
            }),
        }
    }
}

/// An extra claim that a server may ask to have included in its token. The
/// server only chooses which extensions are included. Sprue derives the value
/// of every extension from data that it holds about the server.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClaimExtension {
    /// Session tags in the format that AWS STS reads from a web identity
    /// token.
    AwsPrincipalTags,
}

/// The claim extensions that were requested for a token.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(transparent)]
pub struct ClaimExtensions(Vec<ClaimExtension>);

impl_sqlx_jsonb!(ClaimExtensions);

impl ClaimExtensions {
    pub fn contains(&self, extension: ClaimExtension) -> bool {
        self.0.contains(&extension)
    }
}

impl From<Vec<ClaimExtension>> for ClaimExtensions {
    fn from(extensions: Vec<ClaimExtension>) -> Self {
        Self(extensions)
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum TokenRequestState {
    Pending,
    Consume,
    Terminated,
    Expired,
}

impl_sqlx_jsonb!(TokenRequestState);

#[derive(Debug, Error)]
#[error("invalid token request state transition")]
pub struct InvalidTokenRequestStateTransition {
    pub from: TokenRequestState,
    pub to: TokenRequestState,
}

impl TokenRequestState {
    pub fn consume(&self) -> Result<Self, InvalidTokenRequestStateTransition> {
        match self {
            Self::Pending => Ok(Self::Consume),
            _ => Err(InvalidTokenRequestStateTransition {
                from: *self,
                to: Self::Consume,
            }),
        }
    }
    pub fn terminate(&self) -> Result<Self, InvalidTokenRequestStateTransition> {
        match self {
            Self::Terminated => Err(InvalidTokenRequestStateTransition {
                from: *self,
                to: Self::Terminated,
            }),
            _ => Ok(Self::Terminated),
        }
    }
    pub fn expire(&self) -> Result<Self, InvalidTokenRequestStateTransition> {
        match self {
            Self::Pending => Ok(Self::Expired),
            Self::Consume => Err(InvalidTokenRequestStateTransition {
                from: *self,
                to: Self::Expired,
            }),
            Self::Terminated => Err(InvalidTokenRequestStateTransition {
                from: *self,
                to: Self::Expired,
            }),
            Self::Expired => Err(InvalidTokenRequestStateTransition {
                from: *self,
                to: Self::Expired,
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct TokenRequest {
    pub id: TypedUuid<TokenRequestId>,
    pub server_registration_id: TypedUuid<ServerRegistrationId>,
    pub nonce: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    /// The audience of the token that this request issues. This is None only
    /// for requests that were made before audiences were recorded.
    pub audience: Option<String>,
    /// The claim extensions that the token issued by this request includes.
    #[serde(default)]
    pub claim_extensions: ClaimExtensions,
    pub state: TokenRequestState,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<TokenRequestModel> for TokenRequest {
    fn from(model: TokenRequestModel) -> Self {
        Self {
            id: model.id,
            server_registration_id: model.server_registration_id,
            nonce: model.nonce,
            expires_at: model.expires_at,
            audience: model.audience,
            claim_extensions: model.claim_extensions,
            state: model.state,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ServerRegistration {
    pub id: TypedUuid<ServerRegistrationId>,
    pub service_id: TypedUuid<ServiceId>,
    pub instance_id: TypedUuid<ServerRegistrationInstanceId>,
    pub project_id: TypedUuid<ProjectId>,
    pub silo_id: TypedUuid<SiloId>,
    pub state: ServerRegistrationState,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ServerRegistrationModel> for ServerRegistration {
    fn from(model: ServerRegistrationModel) -> Self {
        Self {
            id: model.id,
            service_id: model.service_id,
            instance_id: model.instance_id,
            project_id: model.project_id,
            silo_id: model.silo_id,
            state: model.state,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[derive(JsonSchema)]
pub enum BlobId {}
impl TypedUuidKind for BlobId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("blob");
        TAG
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct Blob {
    pub id: TypedUuid<BlobId>,
    pub service_id: TypedUuid<ServiceId>,
    pub server_registration_id: TypedUuid<ServerRegistrationId>,
    pub blob_time: DateTime<Utc>,
    pub size: i64,
    pub total_size: i64,
    pub state: BlobState,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum BlobState {
    Pending,
    Uploading(BlobUploadState),
    Transferring(BlobTransferState),
    Cancelled,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum BlobUploadState {
    Started,
    Complete,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum BlobTransferState {
    Started,
    Complete,
    Failed,
}

impl_sqlx_jsonb!(BlobState);

#[derive(Debug, Error)]
#[error("invalid token request state transition")]
pub struct InvalidBlobStateTransition {
    pub from: BlobState,
    pub to: BlobState,
}

impl BlobState {
    pub fn start_upload(&self) -> Result<Self, InvalidBlobStateTransition> {
        match self {
            Self::Pending => Ok(Self::Uploading(BlobUploadState::Started)),
            _ => Err(InvalidBlobStateTransition {
                from: *self,
                to: Self::Uploading(BlobUploadState::Started),
            }),
        }
    }
    pub fn complete_upload(&self) -> Result<Self, InvalidBlobStateTransition> {
        match self {
            Self::Uploading(BlobUploadState::Started) => {
                Ok(Self::Uploading(BlobUploadState::Complete))
            }
            _ => Err(InvalidBlobStateTransition {
                from: *self,
                to: Self::Uploading(BlobUploadState::Complete),
            }),
        }
    }
    pub fn start_transfer(&self) -> Result<Self, InvalidBlobStateTransition> {
        match self {
            Self::Uploading(BlobUploadState::Complete) => {
                Ok(Self::Transferring(BlobTransferState::Started))
            }
            Self::Transferring(BlobTransferState::Failed) => {
                Ok(Self::Transferring(BlobTransferState::Started))
            }
            _ => Err(InvalidBlobStateTransition {
                from: *self,
                to: Self::Transferring(BlobTransferState::Started),
            }),
        }
    }
    pub fn complete_transfer(&self) -> Result<Self, InvalidBlobStateTransition> {
        match self {
            Self::Transferring(BlobTransferState::Started) => {
                Ok(Self::Transferring(BlobTransferState::Complete))
            }
            _ => Err(InvalidBlobStateTransition {
                from: *self,
                to: Self::Transferring(BlobTransferState::Complete),
            }),
        }
    }
    pub fn fail_transfer(&self) -> Result<Self, InvalidBlobStateTransition> {
        match self {
            Self::Transferring(BlobTransferState::Started) => {
                Ok(Self::Transferring(BlobTransferState::Failed))
            }
            _ => Err(InvalidBlobStateTransition {
                from: *self,
                to: Self::Transferring(BlobTransferState::Failed),
            }),
        }
    }
    pub fn cancel(&self) -> Result<Self, InvalidBlobStateTransition> {
        match self {
            Self::Cancelled => Err(InvalidBlobStateTransition {
                from: *self,
                to: Self::Transferring(BlobTransferState::Complete),
            }),
            _ => Ok(Self::Cancelled),
        }
    }
}

impl From<BlobModel> for Blob {
    fn from(model: BlobModel) -> Self {
        Self {
            id: model.id,
            service_id: model.service_id,
            server_registration_id: model.server_registration_id,
            blob_time: model.blob_time,
            size: model.size,
            total_size: model.total_size,
            state: model.state,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[derive(JsonSchema)]
pub enum HealthCheckId {}
impl TypedUuidKind for HealthCheckId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("healthcheck");
        TAG
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct HealthCheck {
    pub id: TypedUuid<HealthCheckId>,
    pub server_registration_id: TypedUuid<ServerRegistrationId>,
    pub checked_in_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl From<HealthCheckModel> for HealthCheck {
    fn from(model: HealthCheckModel) -> Self {
        Self {
            id: model.id,
            server_registration_id: model.server_registration_id,
            checked_in_at: model.checked_in_at,
            created_at: model.created_at,
        }
    }
}

#[derive(JsonSchema)]
pub enum IdempotentRequestId {}
impl TypedUuidKind for IdempotentRequestId {
    fn tag() -> TypedUuidTag {
        const TAG: TypedUuidTag = TypedUuidTag::new("idempotent_request");
        TAG
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum IdempotentRequestState {
    Processing,
    Complete,
}

impl_sqlx_jsonb!(IdempotentRequestState);

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct IdempotentRequest<T> {
    pub id: TypedUuid<IdempotentRequestId>,
    pub server_registration_id: TypedUuid<ServerRegistrationId>,
    pub idempotency_key: String,
    pub response: Option<T>,
    pub state: IdempotentRequestState,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Error)]
#[error("Can not deserialize value")]
pub struct InvalidValue;

impl<T> TryFrom<IdempotentRequestModel> for IdempotentRequest<T>
where
    T: DeserializeOwned,
{
    type Error = InvalidValue;
    fn try_from(model: IdempotentRequestModel) -> Result<Self, Self::Error> {
        Ok(Self {
            id: model.id,
            server_registration_id: model.server_registration_id,
            idempotency_key: model.idempotency_key,
            response: model
                .response
                .map(|r| serde_json::from_value(r))
                .transpose()
                .map_err(|_| InvalidValue)?,
            state: model.state,
            expires_at: model.expires_at,
            created_at: model.created_at,
            updated_at: model.updated_at,
        })
    }
}
