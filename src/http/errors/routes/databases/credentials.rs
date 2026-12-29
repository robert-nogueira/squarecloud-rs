use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `GET /databases/{database_id}/credentials/certificate`,
/// returned by
/// [`DatabaseResource::certificate`](crate::resources::DatabaseResource::certificate).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetDatabaseCertificateError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// The database is stopped; start it before requesting credentials.
    DatabaseNotRunning,
    /// The requested content could not be read from the cluster.
    ReadFailed,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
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
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetDatabaseCertificateError,
    [
        "DATABASE_NOT_FOUND",
        "DATABASE_NOT_RUNNING",
        "READ_FAILED",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `POST /databases/{database_id}/credentials/reset`, returned
/// by
/// [`DatabaseResource::redefine_credential`](crate::resources::DatabaseResource::redefine_credential).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostDatabaseCredentialsResetError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// The database is stopped; start it before requesting credentials.
    DatabaseNotRunning,
    /// `reset` was not `"password"` or `"certificate"`.
    InvalidResetType,
    /// The credential rotation was rejected by the cluster.
    ResetFailed,
    /// A snapshot restore is currently running for this database;
    /// wait for it to finish.
    RestoreInProgress,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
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
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// The database is being upgraded to a new version, and the request
    /// changed nothing. Try again in a few minutes.
    UpgradeInProgress,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostDatabaseCredentialsResetError,
    [
        "DATABASE_NOT_FOUND",
        "DATABASE_NOT_RUNNING",
        "INVALID_RESET_TYPE",
        "RESET_FAILED",
        "RESTORE_IN_PROGRESS",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
        "PERMISSION_DENIED",
        "UPGRADE_IN_PROGRESS",
    ]
);

/// Error codes of
/// [`DatabaseResource::redefine_credential`](crate::resources::DatabaseResource::redefine_credential):
/// those of the reset and, for a certificate, of reading the new one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum RedefineCredentialError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// The database is stopped; start it before requesting credentials.
    DatabaseNotRunning,
    /// `reset` was not `"password"` or `"certificate"`.
    InvalidResetType,
    /// The credential rotation was rejected by the cluster.
    ResetFailed,
    /// The requested content could not be read from the cluster.
    ReadFailed,
    /// A snapshot restore is currently running for this database;
    /// wait for it to finish.
    RestoreInProgress,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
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
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// The database is being upgraded to a new version, and the request
    /// changed nothing. Try again in a few minutes.
    UpgradeInProgress,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    RedefineCredentialError,
    [
        "DATABASE_NOT_FOUND",
        "DATABASE_NOT_RUNNING",
        "INVALID_RESET_TYPE",
        "RESET_FAILED",
        "READ_FAILED",
        "RESTORE_IN_PROGRESS",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
        "PERMISSION_DENIED",
        "UPGRADE_IN_PROGRESS",
    ]
);
