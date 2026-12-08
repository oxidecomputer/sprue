// The contents of this file are generated; do not modify them.

use sprue_sdk::*;

use anyhow::Context as _;
use sprue_sdk::*;
pub struct Cli<T: CliConfig> {
    client: Client,
    config: T,
}

impl<T: CliConfig> Cli<T> {
    pub fn new(client: Client, config: T) -> Self {
        Self { client, config }
    }

    pub fn get_command(cmd: CliCommand) -> ::clap::Command {
        match cmd {
            CliCommand::JwksJson => Self::cli_jwks_json(),
            CliCommand::OpenidConfiguration => Self::cli_openid_configuration(),
            CliCommand::ListApiUsers => Self::cli_list_api_users(),
            CliCommand::CreateApiUser => Self::cli_create_api_user(),
            CliCommand::GetApiUser => Self::cli_get_api_user(),
            CliCommand::UpdateApiUser => Self::cli_update_api_user(),
            CliCommand::SetApiUserContactEmail => Self::cli_set_api_user_contact_email(),
            CliCommand::AddApiUserToGroup => Self::cli_add_api_user_to_group(),
            CliCommand::RemoveApiUserFromGroup => Self::cli_remove_api_user_from_group(),
            CliCommand::LinkProvider => Self::cli_link_provider(),
            CliCommand::AddApiUserPermission => Self::cli_add_api_user_permission(),
            CliCommand::RemoveApiUserPermission => Self::cli_remove_api_user_permission(),
            CliCommand::ListApiUserTokens => Self::cli_list_api_user_tokens(),
            CliCommand::CreateApiUserToken => Self::cli_create_api_user_token(),
            CliCommand::GetApiUserToken => Self::cli_get_api_user_token(),
            CliCommand::DeleteApiUserToken => Self::cli_delete_api_user_token(),
            CliCommand::CreateLinkToken => Self::cli_create_link_token(),
            CliCommand::CancelBlobUpload => Self::cli_cancel_blob_upload(),
            CliCommand::CompleteBlobUpload => Self::cli_complete_blob_upload(),
            CliCommand::ResetBlobUpload => Self::cli_reset_blob_upload(),
            CliCommand::WriteBlobUpload => Self::cli_write_blob_upload(),
            CliCommand::GetGroups => Self::cli_get_groups(),
            CliCommand::CreateGroup => Self::cli_create_group(),
            CliCommand::UpdateGroup => Self::cli_update_group(),
            CliCommand::DeleteGroup => Self::cli_delete_group(),
            CliCommand::GetGroupMembers => Self::cli_get_group_members(),
            CliCommand::MagicLinkExchange => Self::cli_magic_link_exchange(),
            CliCommand::MagicLinkSend => Self::cli_magic_link_send(),
            CliCommand::AuthzCodeRedirect => Self::cli_authz_code_redirect(),
            CliCommand::AuthzCodeCallback => Self::cli_authz_code_callback(),
            CliCommand::AuthzCodeExchange => Self::cli_authz_code_exchange(),
            CliCommand::GetDeviceProvider => Self::cli_get_device_provider(),
            CliCommand::DeviceAuthz => Self::cli_device_authz(),
            CliCommand::ExchangeDeviceToken => Self::cli_exchange_device_token(),
            CliCommand::GetWebPkceProvider => Self::cli_get_web_pkce_provider(),
            CliCommand::ListMagicLinks => Self::cli_list_magic_links(),
            CliCommand::CreateMagicLink => Self::cli_create_magic_link(),
            CliCommand::GetMagicLink => Self::cli_get_magic_link(),
            CliCommand::CreateMagicLinkRedirectUri => Self::cli_create_magic_link_redirect_uri(),
            CliCommand::DeleteMagicLinkRedirectUri => Self::cli_delete_magic_link_redirect_uri(),
            CliCommand::CreateMagicLinkSecret => Self::cli_create_magic_link_secret(),
            CliCommand::DeleteMagicLinkSecret => Self::cli_delete_magic_link_secret(),
            CliCommand::GetMappers => Self::cli_get_mappers(),
            CliCommand::CreateMapper => Self::cli_create_mapper(),
            CliCommand::DeleteMapper => Self::cli_delete_mapper(),
            CliCommand::ListOauthClients => Self::cli_list_oauth_clients(),
            CliCommand::CreateOauthClient => Self::cli_create_oauth_client(),
            CliCommand::GetOauthClient => Self::cli_get_oauth_client(),
            CliCommand::CreateOauthClientRedirectUri => {
                Self::cli_create_oauth_client_redirect_uri()
            }
            CliCommand::DeleteOauthClientRedirectUri => {
                Self::cli_delete_oauth_client_redirect_uri()
            }
            CliCommand::CreateOauthClientSecret => Self::cli_create_oauth_client_secret(),
            CliCommand::DeleteOauthClientSecret => Self::cli_delete_oauth_client_secret(),
            CliCommand::ProveRegistration => Self::cli_prove_registration(),
            CliCommand::GetSelf => Self::cli_get_self(),
            CliCommand::DeleteServer => Self::cli_delete_server(),
            CliCommand::AcceptServer => Self::cli_accept_server(),
            CliCommand::ListServerBlobs => Self::cli_list_server_blobs(),
            CliCommand::RegisterBlob => Self::cli_register_blob(),
            CliCommand::ListServerCheckins => Self::cli_list_server_checkins(),
            CliCommand::CheckinServer => Self::cli_checkin_server(),
            CliCommand::RegisterOidcTokenRequest => Self::cli_register_oidc_token_request(),
            CliCommand::ProveOidcTokenRequest => Self::cli_prove_oidc_token_request(),
            CliCommand::RejectServer => Self::cli_reject_server(),
            CliCommand::TerminateServer => Self::cli_terminate_server(),
            CliCommand::ListServices => Self::cli_list_services(),
            CliCommand::CreateService => Self::cli_create_service(),
            CliCommand::GetService => Self::cli_get_service(),
            CliCommand::DeleteService => Self::cli_delete_service(),
            CliCommand::ListDeployments => Self::cli_list_deployments(),
            CliCommand::CreateDeployment => Self::cli_create_deployment(),
            CliCommand::GetDeployment => Self::cli_get_deployment(),
            CliCommand::DeleteDeployment => Self::cli_delete_deployment(),
            CliCommand::RegisterServer => Self::cli_register_server(),
            CliCommand::GetServiceServers => Self::cli_get_service_servers(),
        }
    }

    pub fn cli_jwks_json() -> ::clap::Command {
        ::clap::Command::new("")
    }

    pub fn cli_openid_configuration() -> ::clap::Command {
        ::clap::Command::new("")
    }

    pub fn cli_list_api_users() -> ::clap::Command {
        ::clap::Command::new("").about("List details for users")
    }

    pub fn cli_create_api_user() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(true)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Create a new user")
    }

    pub fn cli_get_api_user() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .about("View details for a user")
    }

    pub fn cli_update_api_user() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(true)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about(
                "Update the permissions assigned to a given user. These replace any \
                 existing\n\npermissions.",
            )
    }

    pub fn cli_set_api_user_contact_email() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("email")
                    .long("email")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Set the contact email for a user")
    }

    pub fn cli_add_api_user_to_group() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("group-id")
                    .long("group-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForAccessGroupId))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Add a user to a group")
    }

    pub fn cli_remove_api_user_from_group() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("group-id")
                    .long("group-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForAccessGroupId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .about("Remove a user from a group")
    }

    pub fn cli_link_provider() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("token")
                    .long("token")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Link an existing login provider to this user")
    }

    pub fn cli_add_api_user_permission() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(true)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Add a single permission to a user")
    }

    pub fn cli_remove_api_user_permission() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(true)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Remove a single permission from a user")
    }

    pub fn cli_list_api_user_tokens() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .about("List api keys for a user")
    }

    pub fn cli_create_api_user_token() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("expires-at")
                    .long("expires-at")
                    .value_parser(::clap::value_parser!(
                        ::chrono::DateTime<::chrono::offset::Utc>
                    ))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Create a new api key for a user")
    }

    pub fn cli_get_api_user_token() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("api-key-id")
                    .long("api-key-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForApiKeyId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .about("View details of an api key for a user")
    }

    pub fn cli_delete_api_user_token() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("api-key-id")
                    .long("api-key-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForApiKeyId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required(true),
            )
            .about("Revoke an api key for a user")
    }

    pub fn cli_create_link_token() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("provider-id")
                    .long("provider-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserProviderId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("user-id")
                    .long("user-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForUserId))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Create a new link token for linking this provider to a different api user")
    }

    pub fn cli_cancel_blob_upload() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("blob")
                    .long("blob")
                    .value_parser(::clap::value_parser!(types::TypedUuidForBlobId))
                    .required(true),
            )
            .about(
                "Cancels a blob so that it can no longer be written to. Any data already sent \
                 will eventually\n\nbe deleted.",
            )
    }

    pub fn cli_complete_blob_upload() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("blob")
                    .long("blob")
                    .value_parser(::clap::value_parser!(types::TypedUuidForBlobId))
                    .required(true),
            )
            .about("Mark a blob as being fully uploaded and ready to be persisted.")
    }

    pub fn cli_reset_blob_upload() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("blob")
                    .long("blob")
                    .value_parser(::clap::value_parser!(types::TypedUuidForBlobId))
                    .required(true),
            )
            .about("Reset a blob to synchronously remove any data already uploaded to this blob.")
    }

    pub fn cli_write_blob_upload() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("blob")
                    .long("blob")
                    .value_parser(::clap::value_parser!(types::TypedUuidForBlobId))
                    .required(true),
            )
            .about(
                "Stream data to fill a registered blob. Any data that is streamed is appended to \
                 any data that\n\nhas already been recieved. Concurrent writes to the same blob \
                 are not supported.",
            )
    }

    pub fn cli_get_groups() -> ::clap::Command {
        ::clap::Command::new("").about("List all groups")
    }

    pub fn cli_create_group() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("name")
                    .long("name")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(true)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Create a group")
    }

    pub fn cli_update_group() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("group-id")
                    .long("group-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForAccessGroupId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("name")
                    .long("name")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(true)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Update a group")
    }

    pub fn cli_delete_group() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("group-id")
                    .long("group-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForAccessGroupId))
                    .required(true),
            )
            .about("Delete a group")
    }

    pub fn cli_get_group_members() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("group-id")
                    .long("group-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForAccessGroupId))
                    .required(true),
            )
            .about("Get members of a group")
    }

    pub fn cli_magic_link_exchange() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("attempt-id")
                    .long("attempt-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForMagicLinkAttemptId))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("channel")
                    .long("channel")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("recipient")
                    .long("recipient")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("secret")
                    .long("secret")
                    .value_parser(::clap::value_parser!(types::SecretString))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Exchange a magic link access code for an access token")
    }

    pub fn cli_magic_link_send() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("channel")
                    .long("channel")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("expires-in")
                    .long("expires-in")
                    .value_parser(::clap::value_parser!(i64))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("medium")
                    .long("medium")
                    .value_parser(::clap::builder::TypedValueParser::map(
                        ::clap::builder::PossibleValuesParser::new([
                            types::MagicLinkMedium::Email.to_string()
                        ]),
                        |s| types::MagicLinkMedium::try_from(s).unwrap(),
                    ))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("recipient")
                    .long("recipient")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("redirect-uri")
                    .long("redirect-uri")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("scope")
                    .long("scope")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("secret")
                    .long("secret")
                    .value_parser(::clap::value_parser!(types::SecretString))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Send a new magic link authentication link")
    }

    pub fn cli_authz_code_redirect() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthClientId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("code-challenge")
                    .long("code-challenge")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(true)
                    .help(
                        "PKCE code challenge (RFC 7636). Required for all authorization code \
                         flows.",
                    ),
            )
            .arg(
                ::clap::Arg::new("code-challenge-method")
                    .long("code-challenge-method")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(true)
                    .help("PKCE code challenge method. Must be \"S256\"."),
            )
            .arg(
                ::clap::Arg::new("provider")
                    .long("provider")
                    .value_parser(::clap::builder::TypedValueParser::map(
                        ::clap::builder::PossibleValuesParser::new([
                            types::OAuthProviderName::Github.to_string(),
                            types::OAuthProviderName::Google.to_string(),
                            types::OAuthProviderName::Zendesk.to_string(),
                        ]),
                        |s| types::OAuthProviderName::try_from(s).unwrap(),
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("redirect-uri")
                    .long("redirect-uri")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("response-type")
                    .long("response-type")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("scope")
                    .long("scope")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("state")
                    .long("state")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(true),
            )
            .about("Generate the remote provider login url and redirect the user")
    }

    pub fn cli_authz_code_callback() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("code")
                    .long("code")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("error")
                    .long("error")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("provider")
                    .long("provider")
                    .value_parser(::clap::builder::TypedValueParser::map(
                        ::clap::builder::PossibleValuesParser::new([
                            types::OAuthProviderName::Github.to_string(),
                            types::OAuthProviderName::Google.to_string(),
                            types::OAuthProviderName::Zendesk.to_string(),
                        ]),
                        |s| types::OAuthProviderName::try_from(s).unwrap(),
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("state")
                    .long("state")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(false),
            )
            .about("Handle return calls from a remote OAuth provider")
    }

    pub fn cli_authz_code_exchange() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthClientId))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("client-secret")
                    .long("client-secret")
                    .value_parser(::clap::value_parser!(types::SecretString))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("code")
                    .long("code")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("code-verifier")
                    .long("code-verifier")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body")
                    .help(
                        "PKCE code verifier (RFC 7636). Required for all authorization code \
                         exchanges.",
                    ),
            )
            .arg(
                ::clap::Arg::new("grant-type")
                    .long("grant-type")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("provider")
                    .long("provider")
                    .value_parser(::clap::builder::TypedValueParser::map(
                        ::clap::builder::PossibleValuesParser::new([
                            types::OAuthProviderName::Github.to_string(),
                            types::OAuthProviderName::Google.to_string(),
                            types::OAuthProviderName::Zendesk.to_string(),
                        ]),
                        |s| types::OAuthProviderName::try_from(s).unwrap(),
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("redirect-uri")
                    .long("redirect-uri")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("request-idp-token")
                    .long("request-idp-token")
                    .value_parser(::clap::value_parser!(bool))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Exchange an authorization code for an access token")
    }

    pub fn cli_get_device_provider() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("provider")
                    .long("provider")
                    .value_parser(::clap::builder::TypedValueParser::map(
                        ::clap::builder::PossibleValuesParser::new([
                            types::OAuthProviderName::Github.to_string(),
                            types::OAuthProviderName::Google.to_string(),
                            types::OAuthProviderName::Zendesk.to_string(),
                        ]),
                        |s| types::OAuthProviderName::try_from(s).unwrap(),
                    ))
                    .required(true),
            )
            .about("Retrieve the metadata about an OAuth provider for device authorization flow")
    }

    pub fn cli_device_authz() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthClientId))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("provider")
                    .long("provider")
                    .value_parser(::clap::builder::TypedValueParser::map(
                        ::clap::builder::PossibleValuesParser::new([
                            types::OAuthProviderName::Github.to_string(),
                            types::OAuthProviderName::Google.to_string(),
                            types::OAuthProviderName::Zendesk.to_string(),
                        ]),
                        |s| types::OAuthProviderName::try_from(s).unwrap(),
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("scope")
                    .long("scope")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about(
                "Initiate a device authorization flow by proxying the request to the\n\nupstream \
                 OAuth provider. Creates a login attempt and returns the upstream device \
                 authorization response.",
            )
    }

    pub fn cli_exchange_device_token() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthClientId))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("device-code")
                    .long("device-code")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("grant-type")
                    .long("grant-type")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("provider")
                    .long("provider")
                    .value_parser(::clap::builder::TypedValueParser::map(
                        ::clap::builder::PossibleValuesParser::new([
                            types::OAuthProviderName::Github.to_string(),
                            types::OAuthProviderName::Google.to_string(),
                            types::OAuthProviderName::Zendesk.to_string(),
                        ]),
                        |s| types::OAuthProviderName::try_from(s).unwrap(),
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about(
                "Exchange an OAuth device code for an access token. The client polls\n\nthis \
                 endpoint until the user completes authorization.",
            )
    }

    pub fn cli_get_web_pkce_provider() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("provider")
                    .long("provider")
                    .value_parser(::clap::builder::TypedValueParser::map(
                        ::clap::builder::PossibleValuesParser::new([
                            types::OAuthProviderName::Github.to_string(),
                            types::OAuthProviderName::Google.to_string(),
                            types::OAuthProviderName::Zendesk.to_string(),
                        ]),
                        |s| types::OAuthProviderName::try_from(s).unwrap(),
                    ))
                    .required(true),
            )
            .about(
                "Retrieve the metadata about an OAuth provider for public PKCE authorization code \
                 flow",
            )
    }

    pub fn cli_list_magic_links() -> ::clap::Command {
        ::clap::Command::new("").about("List Magic Link clients")
    }

    pub fn cli_create_magic_link() -> ::clap::Command {
        ::clap::Command::new("").about("Create a new Magic Link Client")
    }

    pub fn cli_get_magic_link() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForMagicLinkId))
                    .required(true),
            )
            .about("Get a Magic Link Client")
    }

    pub fn cli_create_magic_link_redirect_uri() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForMagicLinkId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("redirect-uri")
                    .long("redirect-uri")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Add a Magic Link client redirect uri")
    }

    pub fn cli_delete_magic_link_redirect_uri() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForMagicLinkId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("redirect-uri-id")
                    .long("redirect-uri-id")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForMagicLinkRedirectUriId
                    ))
                    .required(true),
            )
            .about("Delete a Magic Link client redirect uri")
    }

    pub fn cli_create_magic_link_secret() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForMagicLinkId))
                    .required(true),
            )
            .about("Add a Magic Link client secret")
    }

    pub fn cli_delete_magic_link_secret() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForMagicLinkId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("secret-id")
                    .long("secret-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForMagicLinkSecretId))
                    .required(true),
            )
            .about("Delete a Magic Link client secret")
    }

    pub fn cli_get_mappers() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("include-depleted")
                    .long("include-depleted")
                    .value_parser(::clap::value_parser!(bool))
                    .required(false)
                    .help("Include depleted mappers in the returned results"),
            )
            .about("List all mappers")
    }

    pub fn cli_create_mapper() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("max-activations")
                    .long("max-activations")
                    .value_parser(::clap::value_parser!(i32))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("name")
                    .long("name")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(true)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Create a mapper")
    }

    pub fn cli_delete_mapper() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("mapper-id")
                    .long("mapper-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForMapperId))
                    .required(true),
            )
            .about("Delete a mapper")
    }

    pub fn cli_list_oauth_clients() -> ::clap::Command {
        ::clap::Command::new("").about("List OAuth clients")
    }

    pub fn cli_create_oauth_client() -> ::clap::Command {
        ::clap::Command::new("").about("Create a new OAuth Client")
    }

    pub fn cli_get_oauth_client() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthClientId))
                    .required(true),
            )
            .about("Get an new OAuth Client")
    }

    pub fn cli_create_oauth_client_redirect_uri() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthClientId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("redirect-uri")
                    .long("redirect-uri")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Add an OAuth client redirect uri")
    }

    pub fn cli_delete_oauth_client_redirect_uri() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthClientId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("redirect-uri-id")
                    .long("redirect-uri-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthRedirectUriId))
                    .required(true),
            )
            .about("Delete an OAuth client redirect uri")
    }

    pub fn cli_create_oauth_client_secret() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthClientId))
                    .required(true),
            )
            .about("Add an OAuth client secret")
    }

    pub fn cli_delete_oauth_client_secret() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("client-id")
                    .long("client-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthClientId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("secret-id")
                    .long("secret-id")
                    .value_parser(::clap::value_parser!(types::TypedUuidForOAuthSecretId))
                    .required(true),
            )
            .about("Delete an OAuth client secret")
    }

    pub fn cli_prove_registration() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("challenge")
                    .long("challenge")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForRegistrationChallengeId
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(true)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Answer a registration challenge with an attestation to register as a server.")
    }

    pub fn cli_get_self() -> ::clap::Command {
        ::clap::Command::new("").about("View details for the calling user")
    }

    pub fn cli_delete_server() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .about("Delete a server registration")
    }

    pub fn cli_accept_server() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .about(
                "Accept a server's request to be added as a representative instance of a service",
            )
    }

    pub fn cli_list_server_blobs() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("limit")
                    .long("limit")
                    .value_parser(::clap::value_parser!(::std::num::NonZeroU32))
                    .required(false)
                    .help("Maximum number of items returned by a single call"),
            )
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .about("List blobs for a server")
    }

    pub fn cli_register_blob() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("blob-time")
                    .long("blob-time")
                    .value_parser(::clap::value_parser!(
                        ::chrono::DateTime<::chrono::offset::Utc>
                    ))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("idempotency-key")
                    .long("idempotency-key")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required(false),
            )
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("size")
                    .long("size")
                    .value_parser(::clap::value_parser!(i64))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about(
                "Register a new blob request to upload a blob to\n\nReturns a blob instance that \
                 the requesting server is authorized to upload to.",
            )
    }

    pub fn cli_list_server_checkins() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("limit")
                    .long("limit")
                    .value_parser(::clap::value_parser!(::std::num::NonZeroU32))
                    .required(false)
                    .help("Maximum number of items returned by a single call"),
            )
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .about("List health check records for a server")
    }

    pub fn cli_checkin_server() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("checked-in-at")
                    .long("checked-in-at")
                    .value_parser(::clap::value_parser!(
                        ::chrono::DateTime<::chrono::offset::Utc>
                    ))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Report a check in of a server for aliveness checks")
    }

    pub fn cli_register_oidc_token_request() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("audience")
                    .long("audience")
                    .value_parser(::clap::value_parser!(types::Audience))
                    .required(false)
                    .help(
                        "The audience of the issued token. The token is issued for sprue itself \
                         when no audience is requested.",
                    ),
            )
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about(
                "Register a request for a server OIDC token.\n\nThe server will be issued a \
                 challenge that it must sign and return to prove its identity. The server may \
                 request any audience for the token. Without one the token is issued for sprue \
                 itself. The server may also opt in to extra claims that third parties require, \
                 such as AWS session tags. The values of these claims are always derived by \
                 sprue. The audience and the extensions are recorded on the request.",
            )
    }

    pub fn cli_prove_oidc_token_request() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("request")
                    .long("request")
                    .value_parser(::clap::value_parser!(types::TypedUuidForTokenRequestId))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(true)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about(
                "Complete a server OIDC token request\n\nServer must provide an attestation that \
                 proves the server's identity along with the challenge that was issued in the \
                 initial request. The token carries the audience that was recorded when the \
                 request was registered.",
            )
    }

    pub fn cli_reject_server() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .about(
                "Reject a server's request to be added as a representative instance of a service",
            )
    }

    pub fn cli_terminate_server() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("server")
                    .long("server")
                    .value_parser(::clap::value_parser!(
                        types::TypedUuidForServerRegistrationId
                    ))
                    .required(true),
            )
            .about("Remove a server from the pool of representative instances of a service")
    }

    pub fn cli_list_services() -> ::clap::Command {
        ::clap::Command::new("").about("List services")
    }

    pub fn cli_create_service() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("name")
                    .long("name")
                    .value_parser(::clap::value_parser!(::std::string::String))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about("Create a new service")
    }

    pub fn cli_get_service() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("service")
                    .long("service")
                    .value_parser(::clap::value_parser!(types::ServiceIdentifier))
                    .required(true),
            )
            .about("Get a service by its id")
    }

    pub fn cli_delete_service() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("service")
                    .long("service")
                    .value_parser(::clap::value_parser!(types::ServiceIdentifier))
                    .required(true),
            )
            .about("Delete a service")
    }

    pub fn cli_list_deployments() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("service")
                    .long("service")
                    .value_parser(::clap::value_parser!(types::ServiceIdentifier))
                    .required(true),
            )
            .about("List all deployments for a service")
    }

    pub fn cli_create_deployment() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("project")
                    .long("project")
                    .value_parser(::clap::value_parser!(types::TypedUuidForProjectId))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("service")
                    .long("service")
                    .value_parser(::clap::value_parser!(types::ServiceIdentifier))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("silo")
                    .long("silo")
                    .value_parser(::clap::value_parser!(types::TypedUuidForSiloId))
                    .required_unless_present("json-body"),
            )
            .arg(
                ::clap::Arg::new("json-body")
                    .long("json-body")
                    .value_name("JSON-FILE")
                    .required(false)
                    .value_parser(::clap::value_parser!(std::path::PathBuf))
                    .help("Path to a file that contains the full json body."),
            )
            .arg(
                ::clap::Arg::new("json-body-schema")
                    .long("json-body-schema")
                    .exclusive(true)
                    .action(::clap::ArgAction::SetTrue)
                    .help("Print the schema for the JSON body and exit."),
            )
            .about(
                "Create a new deployment for a service\n\nA deployment represents a project/silo \
                 pair where the service is deployed.",
            )
    }

    pub fn cli_get_deployment() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("deployment")
                    .long("deployment")
                    .value_parser(::clap::value_parser!(types::TypedUuidForDeploymentId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("service")
                    .long("service")
                    .value_parser(::clap::value_parser!(types::ServiceIdentifier))
                    .required(true),
            )
            .about("Get a deployment by its id")
    }

    pub fn cli_delete_deployment() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("deployment")
                    .long("deployment")
                    .value_parser(::clap::value_parser!(types::TypedUuidForDeploymentId))
                    .required(true),
            )
            .arg(
                ::clap::Arg::new("service")
                    .long("service")
                    .value_parser(::clap::value_parser!(types::ServiceIdentifier))
                    .required(true),
            )
            .about("Delete a deployment from a service")
    }

    pub fn cli_register_server() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("service")
                    .long("service")
                    .value_parser(::clap::value_parser!(types::ServiceIdentifier))
                    .required(true),
            )
            .about(
                "Request a challenge for registering a server as an instance of a service\n\nThe \
                 server must answer the challenge with an attestation. The registration is only \
                 created once that attestation has been verified, and it is then either accepted \
                 by policy or by manual intervention.",
            )
    }

    pub fn cli_get_service_servers() -> ::clap::Command {
        ::clap::Command::new("")
            .arg(
                ::clap::Arg::new("service")
                    .long("service")
                    .value_parser(::clap::value_parser!(types::ServiceIdentifier))
                    .required(true),
            )
            .about("Get all servers registered for a service")
    }

    pub async fn execute(
        &self,
        cmd: CliCommand,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        match cmd {
            CliCommand::JwksJson => self.execute_jwks_json(matches).await,
            CliCommand::OpenidConfiguration => self.execute_openid_configuration(matches).await,
            CliCommand::ListApiUsers => self.execute_list_api_users(matches).await,
            CliCommand::CreateApiUser => self.execute_create_api_user(matches).await,
            CliCommand::GetApiUser => self.execute_get_api_user(matches).await,
            CliCommand::UpdateApiUser => self.execute_update_api_user(matches).await,
            CliCommand::SetApiUserContactEmail => {
                self.execute_set_api_user_contact_email(matches).await
            }
            CliCommand::AddApiUserToGroup => self.execute_add_api_user_to_group(matches).await,
            CliCommand::RemoveApiUserFromGroup => {
                self.execute_remove_api_user_from_group(matches).await
            }
            CliCommand::LinkProvider => self.execute_link_provider(matches).await,
            CliCommand::AddApiUserPermission => self.execute_add_api_user_permission(matches).await,
            CliCommand::RemoveApiUserPermission => {
                self.execute_remove_api_user_permission(matches).await
            }
            CliCommand::ListApiUserTokens => self.execute_list_api_user_tokens(matches).await,
            CliCommand::CreateApiUserToken => self.execute_create_api_user_token(matches).await,
            CliCommand::GetApiUserToken => self.execute_get_api_user_token(matches).await,
            CliCommand::DeleteApiUserToken => self.execute_delete_api_user_token(matches).await,
            CliCommand::CreateLinkToken => self.execute_create_link_token(matches).await,
            CliCommand::CancelBlobUpload => self.execute_cancel_blob_upload(matches).await,
            CliCommand::CompleteBlobUpload => self.execute_complete_blob_upload(matches).await,
            CliCommand::ResetBlobUpload => self.execute_reset_blob_upload(matches).await,
            CliCommand::WriteBlobUpload => self.execute_write_blob_upload(matches).await,
            CliCommand::GetGroups => self.execute_get_groups(matches).await,
            CliCommand::CreateGroup => self.execute_create_group(matches).await,
            CliCommand::UpdateGroup => self.execute_update_group(matches).await,
            CliCommand::DeleteGroup => self.execute_delete_group(matches).await,
            CliCommand::GetGroupMembers => self.execute_get_group_members(matches).await,
            CliCommand::MagicLinkExchange => self.execute_magic_link_exchange(matches).await,
            CliCommand::MagicLinkSend => self.execute_magic_link_send(matches).await,
            CliCommand::AuthzCodeRedirect => self.execute_authz_code_redirect(matches).await,
            CliCommand::AuthzCodeCallback => self.execute_authz_code_callback(matches).await,
            CliCommand::AuthzCodeExchange => self.execute_authz_code_exchange(matches).await,
            CliCommand::GetDeviceProvider => self.execute_get_device_provider(matches).await,
            CliCommand::DeviceAuthz => self.execute_device_authz(matches).await,
            CliCommand::ExchangeDeviceToken => self.execute_exchange_device_token(matches).await,
            CliCommand::GetWebPkceProvider => self.execute_get_web_pkce_provider(matches).await,
            CliCommand::ListMagicLinks => self.execute_list_magic_links(matches).await,
            CliCommand::CreateMagicLink => self.execute_create_magic_link(matches).await,
            CliCommand::GetMagicLink => self.execute_get_magic_link(matches).await,
            CliCommand::CreateMagicLinkRedirectUri => {
                self.execute_create_magic_link_redirect_uri(matches).await
            }
            CliCommand::DeleteMagicLinkRedirectUri => {
                self.execute_delete_magic_link_redirect_uri(matches).await
            }
            CliCommand::CreateMagicLinkSecret => {
                self.execute_create_magic_link_secret(matches).await
            }
            CliCommand::DeleteMagicLinkSecret => {
                self.execute_delete_magic_link_secret(matches).await
            }
            CliCommand::GetMappers => self.execute_get_mappers(matches).await,
            CliCommand::CreateMapper => self.execute_create_mapper(matches).await,
            CliCommand::DeleteMapper => self.execute_delete_mapper(matches).await,
            CliCommand::ListOauthClients => self.execute_list_oauth_clients(matches).await,
            CliCommand::CreateOauthClient => self.execute_create_oauth_client(matches).await,
            CliCommand::GetOauthClient => self.execute_get_oauth_client(matches).await,
            CliCommand::CreateOauthClientRedirectUri => {
                self.execute_create_oauth_client_redirect_uri(matches).await
            }
            CliCommand::DeleteOauthClientRedirectUri => {
                self.execute_delete_oauth_client_redirect_uri(matches).await
            }
            CliCommand::CreateOauthClientSecret => {
                self.execute_create_oauth_client_secret(matches).await
            }
            CliCommand::DeleteOauthClientSecret => {
                self.execute_delete_oauth_client_secret(matches).await
            }
            CliCommand::ProveRegistration => self.execute_prove_registration(matches).await,
            CliCommand::GetSelf => self.execute_get_self(matches).await,
            CliCommand::DeleteServer => self.execute_delete_server(matches).await,
            CliCommand::AcceptServer => self.execute_accept_server(matches).await,
            CliCommand::ListServerBlobs => self.execute_list_server_blobs(matches).await,
            CliCommand::RegisterBlob => self.execute_register_blob(matches).await,
            CliCommand::ListServerCheckins => self.execute_list_server_checkins(matches).await,
            CliCommand::CheckinServer => self.execute_checkin_server(matches).await,
            CliCommand::RegisterOidcTokenRequest => {
                self.execute_register_oidc_token_request(matches).await
            }
            CliCommand::ProveOidcTokenRequest => {
                self.execute_prove_oidc_token_request(matches).await
            }
            CliCommand::RejectServer => self.execute_reject_server(matches).await,
            CliCommand::TerminateServer => self.execute_terminate_server(matches).await,
            CliCommand::ListServices => self.execute_list_services(matches).await,
            CliCommand::CreateService => self.execute_create_service(matches).await,
            CliCommand::GetService => self.execute_get_service(matches).await,
            CliCommand::DeleteService => self.execute_delete_service(matches).await,
            CliCommand::ListDeployments => self.execute_list_deployments(matches).await,
            CliCommand::CreateDeployment => self.execute_create_deployment(matches).await,
            CliCommand::GetDeployment => self.execute_get_deployment(matches).await,
            CliCommand::DeleteDeployment => self.execute_delete_deployment(matches).await,
            CliCommand::RegisterServer => self.execute_register_server(matches).await,
            CliCommand::GetServiceServers => self.execute_get_service_servers(matches).await,
        }
    }

    pub async fn execute_jwks_json(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.jwks_json();
        self.config.execute_jwks_json(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_openid_configuration(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.openid_configuration();
        self.config
            .execute_openid_configuration(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_list_api_users(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.list_api_users();
        self.config.execute_list_api_users(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_api_user(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_api_user();
        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::ApiUserUpdateParamsForApiPermissions>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value =
                serde_json::from_str::<types::ApiUserUpdateParamsForApiPermissions>(&body_txt)
                    .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_create_api_user(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_api_user(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.get_api_user();
        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        self.config.execute_get_api_user(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_update_api_user(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.update_api_user();
        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::ApiUserUpdateParamsForApiPermissions>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value =
                serde_json::from_str::<types::ApiUserUpdateParamsForApiPermissions>(&body_txt)
                    .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_update_api_user(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_set_api_user_contact_email(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.set_api_user_contact_email();
        if let Some(value) = matches.get_one::<::std::string::String>("email") {
            request = request.body_map(|body| body.email(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::ApiUserEmailUpdateParams>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::ApiUserEmailUpdateParams>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_set_api_user_contact_email(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_add_api_user_to_group(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.add_api_user_to_group();
        if let Some(value) = matches.get_one::<types::TypedUuidForAccessGroupId>("group-id") {
            request = request.body_map(|body| body.group_id(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config.json_body_schema::<types::AddGroupBody>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::AddGroupBody>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_add_api_user_to_group(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_remove_api_user_from_group(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.remove_api_user_from_group();
        if let Some(value) = matches.get_one::<types::TypedUuidForAccessGroupId>("group-id") {
            request = request.group_id(value.clone());
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        self.config
            .execute_remove_api_user_from_group(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_link_provider(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.link_provider();
        if let Some(value) = matches.get_one::<::std::string::String>("token") {
            request = request.body_map(|body| body.token(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::ApiUserProviderLinkPayload>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::ApiUserProviderLinkPayload>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_link_provider(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_add_api_user_permission(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.add_api_user_permission();
        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::ApiUserPermissionParamsForApiPermissions>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value =
                serde_json::from_str::<types::ApiUserPermissionParamsForApiPermissions>(&body_txt)
                    .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_add_api_user_permission(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_remove_api_user_permission(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.remove_api_user_permission();
        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::ApiUserPermissionParamsForApiPermissions>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value =
                serde_json::from_str::<types::ApiUserPermissionParamsForApiPermissions>(&body_txt)
                    .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_remove_api_user_permission(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_list_api_user_tokens(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.list_api_user_tokens();
        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        self.config
            .execute_list_api_user_tokens(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_api_user_token(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_api_user_token();
        if let Some(value) =
            matches.get_one::<::chrono::DateTime<::chrono::offset::Utc>>("expires-at")
        {
            request = request.body_map(|body| body.expires_at(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::ApiKeyCreateParamsForApiPermissions>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value =
                serde_json::from_str::<types::ApiKeyCreateParamsForApiPermissions>(&body_txt)
                    .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_create_api_user_token(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_api_user_token(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.get_api_user_token();
        if let Some(value) = matches.get_one::<types::TypedUuidForApiKeyId>("api-key-id") {
            request = request.api_key_id(value.clone());
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        self.config
            .execute_get_api_user_token(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_api_user_token(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.delete_api_user_token();
        if let Some(value) = matches.get_one::<types::TypedUuidForApiKeyId>("api-key-id") {
            request = request.api_key_id(value.clone());
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.user_id(value.clone());
        }

        self.config
            .execute_delete_api_user_token(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_link_token(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_link_token();
        if let Some(value) = matches.get_one::<types::TypedUuidForUserProviderId>("provider-id") {
            request = request.provider_id(value.clone());
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForUserId>("user-id") {
            request = request.body_map(|body| body.user_id(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::ApiUserLinkRequestPayload>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::ApiUserLinkRequestPayload>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_create_link_token(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_cancel_blob_upload(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.cancel_blob_upload();
        if let Some(value) = matches.get_one::<types::TypedUuidForBlobId>("blob") {
            request = request.blob(value.clone());
        }

        self.config
            .execute_cancel_blob_upload(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_complete_blob_upload(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.complete_blob_upload();
        if let Some(value) = matches.get_one::<types::TypedUuidForBlobId>("blob") {
            request = request.blob(value.clone());
        }

        self.config
            .execute_complete_blob_upload(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_reset_blob_upload(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.reset_blob_upload();
        if let Some(value) = matches.get_one::<types::TypedUuidForBlobId>("blob") {
            request = request.blob(value.clone());
        }

        self.config
            .execute_reset_blob_upload(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_write_blob_upload(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.write_blob_upload();
        if let Some(value) = matches.get_one::<types::TypedUuidForBlobId>("blob") {
            request = request.blob(value.clone());
        }

        self.config
            .execute_write_blob_upload(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_groups(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.get_groups();
        self.config.execute_get_groups(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_group(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.create_group();
        if let Some(value) = matches.get_one::<::std::string::String>("name") {
            request = request.body_map(|body| body.name(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::AccessGroupUpdateParamsForApiPermissions>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value =
                serde_json::from_str::<types::AccessGroupUpdateParamsForApiPermissions>(&body_txt)
                    .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_create_group(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_update_group(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.update_group();
        if let Some(value) = matches.get_one::<types::TypedUuidForAccessGroupId>("group-id") {
            request = request.group_id(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("name") {
            request = request.body_map(|body| body.name(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::AccessGroupUpdateParamsForApiPermissions>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value =
                serde_json::from_str::<types::AccessGroupUpdateParamsForApiPermissions>(&body_txt)
                    .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_update_group(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_group(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.delete_group();
        if let Some(value) = matches.get_one::<types::TypedUuidForAccessGroupId>("group-id") {
            request = request.group_id(value.clone());
        }

        self.config.execute_delete_group(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_group_members(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.get_group_members();
        if let Some(value) = matches.get_one::<types::TypedUuidForAccessGroupId>("group-id") {
            request = request.group_id(value.clone());
        }

        self.config
            .execute_get_group_members(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_magic_link_exchange(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.magic_link_exchange();
        if let Some(value) = matches.get_one::<types::TypedUuidForMagicLinkAttemptId>("attempt-id")
        {
            request = request.body_map(|body| body.attempt_id(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("channel") {
            request = request.channel(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("recipient") {
            request = request.body_map(|body| body.recipient(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::SecretString>("secret") {
            request = request.body_map(|body| body.secret(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::MagicLinkExchangeRequest>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::MagicLinkExchangeRequest>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_magic_link_exchange(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_magic_link_send(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.magic_link_send();
        if let Some(value) = matches.get_one::<::std::string::String>("channel") {
            request = request.channel(value.clone());
        }

        if let Some(value) = matches.get_one::<i64>("expires-in") {
            request = request.body_map(|body| body.expires_in(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::MagicLinkMedium>("medium") {
            request = request.body_map(|body| body.medium(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("recipient") {
            request = request.body_map(|body| body.recipient(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("redirect-uri") {
            request = request.body_map(|body| body.redirect_uri(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("scope") {
            request = request.body_map(|body| body.scope(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::SecretString>("secret") {
            request = request.body_map(|body| body.secret(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::MagicLinkSendRequest>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::MagicLinkSendRequest>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_magic_link_send(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_authz_code_redirect(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.authz_code_redirect();
        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthClientId>("client-id") {
            request = request.client_id(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("code-challenge") {
            request = request.code_challenge(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("code-challenge-method") {
            request = request.code_challenge_method(value.clone());
        }

        if let Some(value) = matches.get_one::<types::OAuthProviderName>("provider") {
            request = request.provider(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("redirect-uri") {
            request = request.redirect_uri(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("response-type") {
            request = request.response_type(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("scope") {
            request = request.scope(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("state") {
            request = request.state(value.clone());
        }

        self.config
            .execute_authz_code_redirect(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                todo!()
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_authz_code_callback(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.authz_code_callback();
        if let Some(value) = matches.get_one::<::std::string::String>("code") {
            request = request.code(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("error") {
            request = request.error(value.clone());
        }

        if let Some(value) = matches.get_one::<types::OAuthProviderName>("provider") {
            request = request.provider(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("state") {
            request = request.state(value.clone());
        }

        self.config
            .execute_authz_code_callback(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                todo!()
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_authz_code_exchange(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.authz_code_exchange();
        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthClientId>("client-id") {
            request = request.body_map(|body| body.client_id(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::SecretString>("client-secret") {
            request = request.body_map(|body| body.client_secret(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("code") {
            request = request.body_map(|body| body.code(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("code-verifier") {
            request = request.body_map(|body| body.code_verifier(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("grant-type") {
            request = request.body_map(|body| body.grant_type(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::OAuthProviderName>("provider") {
            request = request.provider(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("redirect-uri") {
            request = request.body_map(|body| body.redirect_uri(value.clone()))
        }

        if let Some(value) = matches.get_one::<bool>("request-idp-token") {
            request = request.request_idp_token(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::OAuthAuthzCodeExchangeBody>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::OAuthAuthzCodeExchangeBody>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_authz_code_exchange(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_device_provider(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.get_device_provider();
        if let Some(value) = matches.get_one::<types::OAuthProviderName>("provider") {
            request = request.provider(value.clone());
        }

        self.config
            .execute_get_device_provider(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_device_authz(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.device_authz();
        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthClientId>("client-id") {
            request = request.body_map(|body| body.client_id(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::OAuthProviderName>("provider") {
            request = request.provider(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("scope") {
            request = request.body_map(|body| body.scope(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::DeviceAuthorizationRequest>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::DeviceAuthorizationRequest>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_device_authz(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                todo!()
            }
            Err(r) => {
                todo!()
            }
        }
    }

    pub async fn execute_exchange_device_token(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.exchange_device_token();
        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthClientId>("client-id") {
            request = request.body_map(|body| body.client_id(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("device-code") {
            request = request.body_map(|body| body.device_code(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("grant-type") {
            request = request.body_map(|body| body.grant_type(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::OAuthProviderName>("provider") {
            request = request.provider(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::DeviceTokenExchangeRequest>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::DeviceTokenExchangeRequest>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_exchange_device_token(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                todo!()
            }
            Err(r) => {
                todo!()
            }
        }
    }

    pub async fn execute_get_web_pkce_provider(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.get_web_pkce_provider();
        if let Some(value) = matches.get_one::<types::OAuthProviderName>("provider") {
            request = request.provider(value.clone());
        }

        self.config
            .execute_get_web_pkce_provider(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_list_magic_links(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.list_magic_links();
        self.config
            .execute_list_magic_links(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_magic_link(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_magic_link();
        self.config
            .execute_create_magic_link(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_magic_link(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.get_magic_link();
        if let Some(value) = matches.get_one::<types::TypedUuidForMagicLinkId>("client-id") {
            request = request.client_id(value.clone());
        }

        self.config.execute_get_magic_link(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_magic_link_redirect_uri(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_magic_link_redirect_uri();
        if let Some(value) = matches.get_one::<types::TypedUuidForMagicLinkId>("client-id") {
            request = request.client_id(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("redirect-uri") {
            request = request.body_map(|body| body.redirect_uri(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::AddMagicLinkRedirectBody>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::AddMagicLinkRedirectBody>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_create_magic_link_redirect_uri(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_magic_link_redirect_uri(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.delete_magic_link_redirect_uri();
        if let Some(value) = matches.get_one::<types::TypedUuidForMagicLinkId>("client-id") {
            request = request.client_id(value.clone());
        }

        if let Some(value) =
            matches.get_one::<types::TypedUuidForMagicLinkRedirectUriId>("redirect-uri-id")
        {
            request = request.redirect_uri_id(value.clone());
        }

        self.config
            .execute_delete_magic_link_redirect_uri(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_magic_link_secret(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_magic_link_secret();
        if let Some(value) = matches.get_one::<types::TypedUuidForMagicLinkId>("client-id") {
            request = request.client_id(value.clone());
        }

        self.config
            .execute_create_magic_link_secret(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_magic_link_secret(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.delete_magic_link_secret();
        if let Some(value) = matches.get_one::<types::TypedUuidForMagicLinkId>("client-id") {
            request = request.client_id(value.clone());
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForMagicLinkSecretId>("secret-id") {
            request = request.secret_id(value.clone());
        }

        self.config
            .execute_delete_magic_link_secret(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_mappers(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.get_mappers();
        if let Some(value) = matches.get_one::<bool>("include-depleted") {
            request = request.include_depleted(value.clone());
        }

        self.config.execute_get_mappers(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_mapper(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.create_mapper();
        if let Some(value) = matches.get_one::<i32>("max-activations") {
            request = request.body_map(|body| body.max_activations(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("name") {
            request = request.body_map(|body| body.name(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config.json_body_schema::<types::CreateMapper>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::CreateMapper>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_create_mapper(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_mapper(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.delete_mapper();
        if let Some(value) = matches.get_one::<types::TypedUuidForMapperId>("mapper-id") {
            request = request.mapper_id(value.clone());
        }

        self.config.execute_delete_mapper(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_list_oauth_clients(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.list_oauth_clients();
        self.config
            .execute_list_oauth_clients(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_oauth_client(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_oauth_client();
        self.config
            .execute_create_oauth_client(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_oauth_client(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.get_oauth_client();
        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthClientId>("client-id") {
            request = request.client_id(value.clone());
        }

        self.config
            .execute_get_oauth_client(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_oauth_client_redirect_uri(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_oauth_client_redirect_uri();
        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthClientId>("client-id") {
            request = request.client_id(value.clone());
        }

        if let Some(value) = matches.get_one::<::std::string::String>("redirect-uri") {
            request = request.body_map(|body| body.redirect_uri(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::AddOAuthClientRedirectBody>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::AddOAuthClientRedirectBody>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_create_oauth_client_redirect_uri(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_oauth_client_redirect_uri(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.delete_oauth_client_redirect_uri();
        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthClientId>("client-id") {
            request = request.client_id(value.clone());
        }

        if let Some(value) =
            matches.get_one::<types::TypedUuidForOAuthRedirectUriId>("redirect-uri-id")
        {
            request = request.redirect_uri_id(value.clone());
        }

        self.config
            .execute_delete_oauth_client_redirect_uri(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_oauth_client_secret(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_oauth_client_secret();
        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthClientId>("client-id") {
            request = request.client_id(value.clone());
        }

        self.config
            .execute_create_oauth_client_secret(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_oauth_client_secret(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.delete_oauth_client_secret();
        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthClientId>("client-id") {
            request = request.client_id(value.clone());
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForOAuthSecretId>("secret-id") {
            request = request.secret_id(value.clone());
        }

        self.config
            .execute_delete_oauth_client_secret(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_prove_registration(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.prove_registration();
        if let Some(value) =
            matches.get_one::<types::TypedUuidForRegistrationChallengeId>("challenge")
        {
            request = request.challenge(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config.json_body_schema::<types::ServerAttestation>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::ServerAttestation>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_prove_registration(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_self(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.get_self();
        self.config.execute_get_self(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_server(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.delete_server();
        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        self.config.execute_delete_server(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_accept_server(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.accept_server();
        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        self.config.execute_accept_server(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_list_server_blobs(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.list_server_blobs();
        if let Some(value) = matches.get_one::<::std::num::NonZeroU32>("limit") {
            request = request.limit(value.clone());
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        self.config
            .execute_list_server_blobs(matches, &mut request)?;
        self.config.list_start::<types::BlobResultsPage>();
        let mut stream = futures::StreamExt::take(
            request.stream(),
            matches
                .get_one::<std::num::NonZeroU32>("limit")
                .map_or(usize::MAX, |x| x.get() as usize),
        );
        loop {
            match futures::TryStreamExt::try_next(&mut stream).await {
                Err(r) => {
                    self.config.list_end_error(&r);
                    return Err(anyhow::Error::new(r));
                }
                Ok(None) => {
                    self.config.list_end_success::<types::BlobResultsPage>();
                    return Ok(());
                }
                Ok(Some(value)) => {
                    self.config.list_item(&value);
                }
            }
        }
    }

    pub async fn execute_register_blob(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.register_blob();
        if let Some(value) =
            matches.get_one::<::chrono::DateTime<::chrono::offset::Utc>>("blob-time")
        {
            request = request.body_map(|body| body.blob_time(value.clone()))
        }

        if let Some(value) = matches.get_one::<::std::string::String>("idempotency-key") {
            request = request.body_map(|body| body.idempotency_key(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        if let Some(value) = matches.get_one::<i64>("size") {
            request = request.body_map(|body| body.size(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config.json_body_schema::<types::RegisterBlobBody>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::RegisterBlobBody>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_register_blob(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_list_server_checkins(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.list_server_checkins();
        if let Some(value) = matches.get_one::<::std::num::NonZeroU32>("limit") {
            request = request.limit(value.clone());
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        self.config
            .execute_list_server_checkins(matches, &mut request)?;
        self.config.list_start::<types::HealthCheckResultsPage>();
        let mut stream = futures::StreamExt::take(
            request.stream(),
            matches
                .get_one::<std::num::NonZeroU32>("limit")
                .map_or(usize::MAX, |x| x.get() as usize),
        );
        loop {
            match futures::TryStreamExt::try_next(&mut stream).await {
                Err(r) => {
                    self.config.list_end_error(&r);
                    return Err(anyhow::Error::new(r));
                }
                Ok(None) => {
                    self.config
                        .list_end_success::<types::HealthCheckResultsPage>();
                    return Ok(());
                }
                Ok(Some(value)) => {
                    self.config.list_item(&value);
                }
            }
        }
    }

    pub async fn execute_checkin_server(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.checkin_server();
        if let Some(value) =
            matches.get_one::<::chrono::DateTime<::chrono::offset::Utc>>("checked-in-at")
        {
            request = request.body_map(|body| body.checked_in_at(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config.json_body_schema::<types::CheckinBody>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::CheckinBody>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_checkin_server(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_register_oidc_token_request(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.register_oidc_token_request();
        if let Some(value) = matches.get_one::<types::Audience>("audience") {
            request = request.body_map(|body| body.audience(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::OidcTokenRequestBody>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::OidcTokenRequestBody>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_register_oidc_token_request(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_prove_oidc_token_request(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.prove_oidc_token_request();
        if let Some(value) = matches.get_one::<types::TypedUuidForTokenRequestId>("request") {
            request = request.body_map(|body| body.request(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        if matches.get_flag("json-body-schema") {
            self.config.json_body_schema::<types::OidcProveBody>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::OidcProveBody>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_prove_oidc_token_request(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_reject_server(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.reject_server();
        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        self.config.execute_reject_server(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_terminate_server(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.terminate_server();
        if let Some(value) = matches.get_one::<types::TypedUuidForServerRegistrationId>("server") {
            request = request.server(value.clone());
        }

        self.config
            .execute_terminate_server(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_list_services(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.list_services();
        self.config.execute_list_services(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_service(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.create_service();
        if let Some(value) = matches.get_one::<::std::string::String>("name") {
            request = request.body_map(|body| body.name(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config.json_body_schema::<types::CreateService>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::CreateService>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config.execute_create_service(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_service(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.get_service();
        if let Some(value) = matches.get_one::<types::ServiceIdentifier>("service") {
            request = request.service(value.clone());
        }

        self.config.execute_get_service(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_service(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.delete_service();
        if let Some(value) = matches.get_one::<types::ServiceIdentifier>("service") {
            request = request.service(value.clone());
        }

        self.config.execute_delete_service(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_list_deployments(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.list_deployments();
        if let Some(value) = matches.get_one::<types::ServiceIdentifier>("service") {
            request = request.service(value.clone());
        }

        self.config
            .execute_list_deployments(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_create_deployment(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.create_deployment();
        if let Some(value) = matches.get_one::<types::TypedUuidForProjectId>("project") {
            request = request.body_map(|body| body.project(value.clone()))
        }

        if let Some(value) = matches.get_one::<types::ServiceIdentifier>("service") {
            request = request.service(value.clone());
        }

        if let Some(value) = matches.get_one::<types::TypedUuidForSiloId>("silo") {
            request = request.body_map(|body| body.silo(value.clone()))
        }

        if matches.get_flag("json-body-schema") {
            self.config
                .json_body_schema::<types::CreateDeploymentBody>();
            return Ok(());
        }

        if let Some(value) = matches.get_one::<std::path::PathBuf>("json-body") {
            let body_txt = std::fs::read_to_string(value)
                .with_context(|| format!("failed to read {}", value.display()))?;
            let body_value = serde_json::from_str::<types::CreateDeploymentBody>(&body_txt)
                .with_context(|| format!("failed to parse {}", value.display()))?;
            request = request.body(body_value);
        }

        self.config
            .execute_create_deployment(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_deployment(&self, matches: &::clap::ArgMatches) -> anyhow::Result<()> {
        let mut request = self.client.get_deployment();
        if let Some(value) = matches.get_one::<types::TypedUuidForDeploymentId>("deployment") {
            request = request.deployment(value.clone());
        }

        if let Some(value) = matches.get_one::<types::ServiceIdentifier>("service") {
            request = request.service(value.clone());
        }

        self.config.execute_get_deployment(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_delete_deployment(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.delete_deployment();
        if let Some(value) = matches.get_one::<types::TypedUuidForDeploymentId>("deployment") {
            request = request.deployment(value.clone());
        }

        if let Some(value) = matches.get_one::<types::ServiceIdentifier>("service") {
            request = request.service(value.clone());
        }

        self.config
            .execute_delete_deployment(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_no_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_register_server(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.register_server();
        if let Some(value) = matches.get_one::<types::ServiceIdentifier>("service") {
            request = request.service(value.clone());
        }

        self.config.execute_register_server(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }

    pub async fn execute_get_service_servers(
        &self,
        matches: &::clap::ArgMatches,
    ) -> anyhow::Result<()> {
        let mut request = self.client.get_service_servers();
        if let Some(value) = matches.get_one::<types::ServiceIdentifier>("service") {
            request = request.service(value.clone());
        }

        self.config
            .execute_get_service_servers(matches, &mut request)?;
        let result = request.send().await;
        match result {
            Ok(r) => {
                self.config.success_item(&r);
                Ok(())
            }
            Err(r) => {
                self.config.error(&r);
                Err(anyhow::Error::new(r))
            }
        }
    }
}

pub trait CliConfig {
    fn success_item<T>(&self, value: &ResponseValue<T>)
    where
        T: schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn success_no_item(&self, value: &ResponseValue<()>);
    fn error<T>(&self, value: &Error<T>)
    where
        T: schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn list_start<T>(&self)
    where
        T: schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn list_item<T>(&self, value: &T)
    where
        T: schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn list_end_success<T>(&self)
    where
        T: schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn list_end_error<T>(&self, value: &Error<T>)
    where
        T: schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn json_body_schema<T>(&self)
    where
        T: schemars::JsonSchema + serde::Serialize + std::fmt::Debug;
    fn execute_jwks_json(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::JwksJson,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_openid_configuration(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::OpenidConfiguration,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_list_api_users(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ListApiUsers,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_api_user(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateApiUser,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_api_user(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetApiUser,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_update_api_user(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::UpdateApiUser,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_set_api_user_contact_email(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::SetApiUserContactEmail,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_add_api_user_to_group(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::AddApiUserToGroup,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_remove_api_user_from_group(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::RemoveApiUserFromGroup,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_link_provider(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::LinkProvider,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_add_api_user_permission(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::AddApiUserPermission,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_remove_api_user_permission(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::RemoveApiUserPermission,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_list_api_user_tokens(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ListApiUserTokens,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_api_user_token(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateApiUserToken,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_api_user_token(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetApiUserToken,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_api_user_token(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteApiUserToken,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_link_token(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateLinkToken,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_cancel_blob_upload(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CancelBlobUpload,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_complete_blob_upload(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CompleteBlobUpload,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_reset_blob_upload(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ResetBlobUpload,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_write_blob_upload(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::WriteBlobUpload,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_groups(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetGroups,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_group(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateGroup,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_update_group(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::UpdateGroup,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_group(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteGroup,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_group_members(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetGroupMembers,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_magic_link_exchange(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::MagicLinkExchange,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_magic_link_send(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::MagicLinkSend,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_authz_code_redirect(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::AuthzCodeRedirect,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_authz_code_callback(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::AuthzCodeCallback,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_authz_code_exchange(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::AuthzCodeExchange,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_device_provider(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetDeviceProvider,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_device_authz(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeviceAuthz,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_exchange_device_token(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ExchangeDeviceToken,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_web_pkce_provider(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetWebPkceProvider,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_list_magic_links(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ListMagicLinks,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_magic_link(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateMagicLink,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_magic_link(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetMagicLink,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_magic_link_redirect_uri(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateMagicLinkRedirectUri,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_magic_link_redirect_uri(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteMagicLinkRedirectUri,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_magic_link_secret(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateMagicLinkSecret,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_magic_link_secret(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteMagicLinkSecret,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_mappers(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetMappers,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_mapper(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateMapper,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_mapper(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteMapper,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_list_oauth_clients(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ListOauthClients,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_oauth_client(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateOauthClient,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_oauth_client(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetOauthClient,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_oauth_client_redirect_uri(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateOauthClientRedirectUri,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_oauth_client_redirect_uri(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteOauthClientRedirectUri,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_oauth_client_secret(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateOauthClientSecret,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_oauth_client_secret(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteOauthClientSecret,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_prove_registration(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ProveRegistration,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_self(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetSelf,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_server(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteServer,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_accept_server(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::AcceptServer,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_list_server_blobs(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ListServerBlobs,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_register_blob(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::RegisterBlob,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_list_server_checkins(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ListServerCheckins,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_checkin_server(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CheckinServer,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_register_oidc_token_request(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::RegisterOidcTokenRequest,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_prove_oidc_token_request(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ProveOidcTokenRequest,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_reject_server(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::RejectServer,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_terminate_server(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::TerminateServer,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_list_services(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ListServices,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_service(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateService,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_service(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetService,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_service(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteService,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_list_deployments(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::ListDeployments,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_create_deployment(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::CreateDeployment,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_deployment(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetDeployment,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_delete_deployment(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::DeleteDeployment,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_register_server(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::RegisterServer,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn execute_get_service_servers(
        &self,
        matches: &::clap::ArgMatches,
        request: &mut builder::GetServiceServers,
    ) -> anyhow::Result<()> {
        Ok(())
    }
}

#[derive(Copy, Clone, Debug)]
pub enum CliCommand {
    JwksJson,
    OpenidConfiguration,
    ListApiUsers,
    CreateApiUser,
    GetApiUser,
    UpdateApiUser,
    SetApiUserContactEmail,
    AddApiUserToGroup,
    RemoveApiUserFromGroup,
    LinkProvider,
    AddApiUserPermission,
    RemoveApiUserPermission,
    ListApiUserTokens,
    CreateApiUserToken,
    GetApiUserToken,
    DeleteApiUserToken,
    CreateLinkToken,
    CancelBlobUpload,
    CompleteBlobUpload,
    ResetBlobUpload,
    WriteBlobUpload,
    GetGroups,
    CreateGroup,
    UpdateGroup,
    DeleteGroup,
    GetGroupMembers,
    MagicLinkExchange,
    MagicLinkSend,
    AuthzCodeRedirect,
    AuthzCodeCallback,
    AuthzCodeExchange,
    GetDeviceProvider,
    DeviceAuthz,
    ExchangeDeviceToken,
    GetWebPkceProvider,
    ListMagicLinks,
    CreateMagicLink,
    GetMagicLink,
    CreateMagicLinkRedirectUri,
    DeleteMagicLinkRedirectUri,
    CreateMagicLinkSecret,
    DeleteMagicLinkSecret,
    GetMappers,
    CreateMapper,
    DeleteMapper,
    ListOauthClients,
    CreateOauthClient,
    GetOauthClient,
    CreateOauthClientRedirectUri,
    DeleteOauthClientRedirectUri,
    CreateOauthClientSecret,
    DeleteOauthClientSecret,
    ProveRegistration,
    GetSelf,
    DeleteServer,
    AcceptServer,
    ListServerBlobs,
    RegisterBlob,
    ListServerCheckins,
    CheckinServer,
    RegisterOidcTokenRequest,
    ProveOidcTokenRequest,
    RejectServer,
    TerminateServer,
    ListServices,
    CreateService,
    GetService,
    DeleteService,
    ListDeployments,
    CreateDeployment,
    GetDeployment,
    DeleteDeployment,
    RegisterServer,
    GetServiceServers,
}

impl CliCommand {
    pub fn iter() -> impl Iterator<Item = CliCommand> {
        vec![
            CliCommand::JwksJson,
            CliCommand::OpenidConfiguration,
            CliCommand::ListApiUsers,
            CliCommand::CreateApiUser,
            CliCommand::GetApiUser,
            CliCommand::UpdateApiUser,
            CliCommand::SetApiUserContactEmail,
            CliCommand::AddApiUserToGroup,
            CliCommand::RemoveApiUserFromGroup,
            CliCommand::LinkProvider,
            CliCommand::AddApiUserPermission,
            CliCommand::RemoveApiUserPermission,
            CliCommand::ListApiUserTokens,
            CliCommand::CreateApiUserToken,
            CliCommand::GetApiUserToken,
            CliCommand::DeleteApiUserToken,
            CliCommand::CreateLinkToken,
            CliCommand::CancelBlobUpload,
            CliCommand::CompleteBlobUpload,
            CliCommand::ResetBlobUpload,
            CliCommand::WriteBlobUpload,
            CliCommand::GetGroups,
            CliCommand::CreateGroup,
            CliCommand::UpdateGroup,
            CliCommand::DeleteGroup,
            CliCommand::GetGroupMembers,
            CliCommand::MagicLinkExchange,
            CliCommand::MagicLinkSend,
            CliCommand::AuthzCodeRedirect,
            CliCommand::AuthzCodeCallback,
            CliCommand::AuthzCodeExchange,
            CliCommand::GetDeviceProvider,
            CliCommand::DeviceAuthz,
            CliCommand::ExchangeDeviceToken,
            CliCommand::GetWebPkceProvider,
            CliCommand::ListMagicLinks,
            CliCommand::CreateMagicLink,
            CliCommand::GetMagicLink,
            CliCommand::CreateMagicLinkRedirectUri,
            CliCommand::DeleteMagicLinkRedirectUri,
            CliCommand::CreateMagicLinkSecret,
            CliCommand::DeleteMagicLinkSecret,
            CliCommand::GetMappers,
            CliCommand::CreateMapper,
            CliCommand::DeleteMapper,
            CliCommand::ListOauthClients,
            CliCommand::CreateOauthClient,
            CliCommand::GetOauthClient,
            CliCommand::CreateOauthClientRedirectUri,
            CliCommand::DeleteOauthClientRedirectUri,
            CliCommand::CreateOauthClientSecret,
            CliCommand::DeleteOauthClientSecret,
            CliCommand::ProveRegistration,
            CliCommand::GetSelf,
            CliCommand::DeleteServer,
            CliCommand::AcceptServer,
            CliCommand::ListServerBlobs,
            CliCommand::RegisterBlob,
            CliCommand::ListServerCheckins,
            CliCommand::CheckinServer,
            CliCommand::RegisterOidcTokenRequest,
            CliCommand::ProveOidcTokenRequest,
            CliCommand::RejectServer,
            CliCommand::TerminateServer,
            CliCommand::ListServices,
            CliCommand::CreateService,
            CliCommand::GetService,
            CliCommand::DeleteService,
            CliCommand::ListDeployments,
            CliCommand::CreateDeployment,
            CliCommand::GetDeployment,
            CliCommand::DeleteDeployment,
            CliCommand::RegisterServer,
            CliCommand::GetServiceServers,
        ]
        .into_iter()
    }

    pub fn operation_id(&self) -> &'static str {
        match self {
            CliCommand::JwksJson => "jwks_json",
            CliCommand::OpenidConfiguration => "openid_configuration",
            CliCommand::ListApiUsers => "list_api_users",
            CliCommand::CreateApiUser => "create_api_user",
            CliCommand::GetApiUser => "get_api_user",
            CliCommand::UpdateApiUser => "update_api_user",
            CliCommand::SetApiUserContactEmail => "set_api_user_contact_email",
            CliCommand::AddApiUserToGroup => "add_api_user_to_group",
            CliCommand::RemoveApiUserFromGroup => "remove_api_user_from_group",
            CliCommand::LinkProvider => "link_provider",
            CliCommand::AddApiUserPermission => "add_api_user_permission",
            CliCommand::RemoveApiUserPermission => "remove_api_user_permission",
            CliCommand::ListApiUserTokens => "list_api_user_tokens",
            CliCommand::CreateApiUserToken => "create_api_user_token",
            CliCommand::GetApiUserToken => "get_api_user_token",
            CliCommand::DeleteApiUserToken => "delete_api_user_token",
            CliCommand::CreateLinkToken => "create_link_token",
            CliCommand::CancelBlobUpload => "cancel_blob_upload",
            CliCommand::CompleteBlobUpload => "complete_blob_upload",
            CliCommand::ResetBlobUpload => "reset_blob_upload",
            CliCommand::WriteBlobUpload => "write_blob_upload",
            CliCommand::GetGroups => "get_groups",
            CliCommand::CreateGroup => "create_group",
            CliCommand::UpdateGroup => "update_group",
            CliCommand::DeleteGroup => "delete_group",
            CliCommand::GetGroupMembers => "get_group_members",
            CliCommand::MagicLinkExchange => "magic_link_exchange",
            CliCommand::MagicLinkSend => "magic_link_send",
            CliCommand::AuthzCodeRedirect => "authz_code_redirect",
            CliCommand::AuthzCodeCallback => "authz_code_callback",
            CliCommand::AuthzCodeExchange => "authz_code_exchange",
            CliCommand::GetDeviceProvider => "get_device_provider",
            CliCommand::DeviceAuthz => "device_authz",
            CliCommand::ExchangeDeviceToken => "exchange_device_token",
            CliCommand::GetWebPkceProvider => "get_web_pkce_provider",
            CliCommand::ListMagicLinks => "list_magic_links",
            CliCommand::CreateMagicLink => "create_magic_link",
            CliCommand::GetMagicLink => "get_magic_link",
            CliCommand::CreateMagicLinkRedirectUri => "create_magic_link_redirect_uri",
            CliCommand::DeleteMagicLinkRedirectUri => "delete_magic_link_redirect_uri",
            CliCommand::CreateMagicLinkSecret => "create_magic_link_secret",
            CliCommand::DeleteMagicLinkSecret => "delete_magic_link_secret",
            CliCommand::GetMappers => "get_mappers",
            CliCommand::CreateMapper => "create_mapper",
            CliCommand::DeleteMapper => "delete_mapper",
            CliCommand::ListOauthClients => "list_oauth_clients",
            CliCommand::CreateOauthClient => "create_oauth_client",
            CliCommand::GetOauthClient => "get_oauth_client",
            CliCommand::CreateOauthClientRedirectUri => "create_oauth_client_redirect_uri",
            CliCommand::DeleteOauthClientRedirectUri => "delete_oauth_client_redirect_uri",
            CliCommand::CreateOauthClientSecret => "create_oauth_client_secret",
            CliCommand::DeleteOauthClientSecret => "delete_oauth_client_secret",
            CliCommand::ProveRegistration => "prove_registration",
            CliCommand::GetSelf => "get_self",
            CliCommand::DeleteServer => "delete_server",
            CliCommand::AcceptServer => "accept_server",
            CliCommand::ListServerBlobs => "list_server_blobs",
            CliCommand::RegisterBlob => "register_blob",
            CliCommand::ListServerCheckins => "list_server_checkins",
            CliCommand::CheckinServer => "checkin_server",
            CliCommand::RegisterOidcTokenRequest => "register_oidc_token_request",
            CliCommand::ProveOidcTokenRequest => "prove_oidc_token_request",
            CliCommand::RejectServer => "reject_server",
            CliCommand::TerminateServer => "terminate_server",
            CliCommand::ListServices => "list_services",
            CliCommand::CreateService => "create_service",
            CliCommand::GetService => "get_service",
            CliCommand::DeleteService => "delete_service",
            CliCommand::ListDeployments => "list_deployments",
            CliCommand::CreateDeployment => "create_deployment",
            CliCommand::GetDeployment => "get_deployment",
            CliCommand::DeleteDeployment => "delete_deployment",
            CliCommand::RegisterServer => "register_server",
            CliCommand::GetServiceServers => "get_service_servers",
        }
    }
}
