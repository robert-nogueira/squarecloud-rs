use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `GET /apps/{app_id}/envs`, returned by
/// [`AppResource::list_envs`](crate::resources::AppResource::list_envs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppEnvsError {
    /// The application is static; static apps don't support environment
    /// variables.
    StaticAppEnvNotSupported,
    /// The variables couldn't be read from the application. Try again.
    ReadFailed,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppEnvsError,
    [
        "STATIC_APP_ENV_NOT_SUPPORTED",
        "READ_FAILED",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `POST /apps/{app_id}/envs`, returned by
/// [`AppResource::upsert_envs`](crate::resources::AppResource::upsert_envs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostAppEnvsError {
    /// `envs` is missing, not an object, or an array.
    InvalidEnvContent,
    /// A variable key exceeds 1024 characters.
    EnvNameTooLong,
    /// A variable value exceeds 4096 characters.
    EnvContentTooLong,
    /// The merged set would exceed 256 environment variables.
    TooManyEnvVars,
    /// The application is static; static apps don't support environment
    /// variables.
    StaticAppEnvNotSupported,
    /// The variables couldn't be read from the application. Try again.
    ReadFailed,
    /// The variables couldn't be written to the application. Try again.
    WriteFailed,
    /// Another request is changing this application's environment
    /// variables; try again in a moment.
    EnvBusy,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A stored variable has a value whose quotes never close, so adding or
    /// removing variables changed nothing. A full replace
    /// ([`overwrite_envs`](crate::resources::AppResource::overwrite_envs))
    /// rewrites it.
    EnvFileUnparseable,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostAppEnvsError,
    [
        "INVALID_ENV_CONTENT",
        "ENV_NAME_TOO_LONG",
        "ENV_CONTENT_TOO_LONG",
        "TOO_MANY_ENV_VARS",
        "STATIC_APP_ENV_NOT_SUPPORTED",
        "READ_FAILED",
        "WRITE_FAILED",
        "ENV_BUSY",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PAYLOAD_TOO_LARGE",
        "PERMISSION_DENIED",
        "ENV_FILE_UNPARSEABLE",
    ]
);

/// Error codes of `PUT /apps/{app_id}/envs`, returned by
/// [`AppResource::overwrite_envs`](crate::resources::AppResource::overwrite_envs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PutAppEnvsError {
    /// `envs` is missing, not an object, or an array.
    InvalidEnvContent,
    /// A variable key exceeds 1024 characters.
    EnvNameTooLong,
    /// A variable value exceeds 4096 characters.
    EnvContentTooLong,
    /// The merged set would exceed 256 environment variables.
    TooManyEnvVars,
    /// The application is static; static apps don't support environment
    /// variables.
    StaticAppEnvNotSupported,
    /// The variables couldn't be read from the application. Try again.
    ReadFailed,
    /// The variables couldn't be written to the application. Try again.
    WriteFailed,
    /// Another request is changing this application's environment
    /// variables; try again in a moment.
    EnvBusy,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PutAppEnvsError,
    [
        "INVALID_ENV_CONTENT",
        "ENV_NAME_TOO_LONG",
        "ENV_CONTENT_TOO_LONG",
        "TOO_MANY_ENV_VARS",
        "STATIC_APP_ENV_NOT_SUPPORTED",
        "READ_FAILED",
        "WRITE_FAILED",
        "ENV_BUSY",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PAYLOAD_TOO_LARGE",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `DELETE /apps/{app_id}/envs`, returned by
/// [`AppResource::delete_envs`](crate::resources::AppResource::delete_envs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteAppEnvsError {
    /// `envs` is missing, not an object, or an array.
    InvalidEnvContent,
    /// A variable key exceeds 1024 characters.
    EnvNameTooLong,
    /// The application is static; static apps don't support environment
    /// variables.
    StaticAppEnvNotSupported,
    /// The variables couldn't be read from the application. Try again.
    ReadFailed,
    /// The variables couldn't be written to the application. Try again.
    WriteFailed,
    /// Another request is changing this application's environment
    /// variables; try again in a moment.
    EnvBusy,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A stored variable has a value whose quotes never close, so adding or
    /// removing variables changed nothing. A full replace
    /// ([`overwrite_envs`](crate::resources::AppResource::overwrite_envs))
    /// rewrites it.
    EnvFileUnparseable,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteAppEnvsError,
    [
        "INVALID_ENV_CONTENT",
        "ENV_NAME_TOO_LONG",
        "STATIC_APP_ENV_NOT_SUPPORTED",
        "READ_FAILED",
        "WRITE_FAILED",
        "ENV_BUSY",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PAYLOAD_TOO_LARGE",
        "PERMISSION_DENIED",
        "ENV_FILE_UNPARSEABLE",
    ]
);
