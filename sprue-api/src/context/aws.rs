// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use newtype_uuid::{GenericUuid, TypedUuid, TypedUuidKind};
use serde::{Deserialize, Serialize};
use sprue_model::{ServerRegistration, Service};
use thiserror::Error;

/// The longest value that AWS accepts for a session tag.
const MAX_TAG_VALUE_LEN: usize = 256;

#[derive(Debug, Error)]
pub enum AwsTagValueError {
    #[error("AWS tag values must be at most {MAX_TAG_VALUE_LEN} bytes")]
    TooLong,
    #[error("AWS tag values may only contain ASCII letters, digits, spaces and _.:/=+-@")]
    InvalidCharacter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AwsTagValue(String);

impl AwsTagValue {
    fn from_id<T: TypedUuidKind>(id: TypedUuid<T>) -> Self {
        Self(id.into_untyped_uuid().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for AwsTagValue {
    type Error = AwsTagValueError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.len() {
            len if len > MAX_TAG_VALUE_LEN => Err(AwsTagValueError::TooLong),
            _ if !value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || " _.:/=+-@".contains(c)) =>
            {
                Err(AwsTagValueError::InvalidCharacter)
            }
            _ => Ok(Self(value)),
        }
    }
}

impl From<AwsTagValue> for String {
    fn from(value: AwsTagValue) -> Self {
        value.0
    }
}

/// The tags claim that AWS STS reads from a web identity token.
#[derive(Debug, Serialize, Deserialize)]
pub struct AwsTags {
    pub principal_tags: AwsPrincipalTags,
}

/// The session tags of a server. AWS expects every tag to hold a list of
/// values, and each of these tags always holds exactly one value.
#[derive(Debug, Serialize, Deserialize)]
pub struct AwsPrincipalTags {
    pub service: [AwsTagValue; 1],
    pub service_id: [AwsTagValue; 1],
    pub server: [AwsTagValue; 1],
    pub instance: [AwsTagValue; 1],
    pub project: [AwsTagValue; 1],
    pub silo: [AwsTagValue; 1],
}

impl AwsTags {
    pub fn new(server: &ServerRegistration, service: &Service) -> Result<Self, AwsTagValueError> {
        Ok(Self {
            principal_tags: AwsPrincipalTags {
                service: [AwsTagValue::try_from(service.name.clone())?],
                service_id: [AwsTagValue::from_id(service.id)],
                server: [AwsTagValue::from_id(server.id)],
                instance: [AwsTagValue::from_id(server.instance_id)],
                project: [AwsTagValue::from_id(server.project_id)],
                silo: [AwsTagValue::from_id(server.silo_id)],
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_values_that_aws_accepts() {
        assert!(AwsTagValue::try_from("my-service_1.0 a:b/c=d+e@f".to_string()).is_ok());
        assert!(AwsTagValue::try_from(String::new()).is_ok());
        assert!(AwsTagValue::try_from("a".repeat(MAX_TAG_VALUE_LEN)).is_ok());
    }

    #[test]
    fn rejects_values_that_aws_rejects() {
        assert!(matches!(
            AwsTagValue::try_from("a".repeat(MAX_TAG_VALUE_LEN + 1)),
            Err(AwsTagValueError::TooLong)
        ));
        assert!(matches!(
            AwsTagValue::try_from("service,name".to_string()),
            Err(AwsTagValueError::InvalidCharacter)
        ));
        assert!(matches!(
            AwsTagValue::try_from("service\nname".to_string()),
            Err(AwsTagValueError::InvalidCharacter)
        ));
    }
}
