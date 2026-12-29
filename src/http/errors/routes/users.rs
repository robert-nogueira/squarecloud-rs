use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `GET /users/me`, returned by
/// [`Client::me`](crate::Client::me).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetUsersMeError {
    /// The API token in the `Authorization` header is invalid or revoked.
    InvalidAccessToken,
    /// The authenticated token does not map to an existing user record.
    UserNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetUsersMeError,
    [
        "INVALID_ACCESS_TOKEN",
        "USER_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
    ]
);

/// Error codes of `GET /users/snapshots`, returned by
/// [`Client::all_snapshots`](crate::Client::all_snapshots).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetUsersSnapshotsError {
    /// The `scope` query parameter is not `applications` or `databases`.
    InvalidScope,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The endpoint requires a higher plan than the account currently has.
    UpgradeRequired,
    /// The resource owner could not be resolved.
    UserNotFound,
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
    /// The snapshot storage can't be reached right now. The snapshots are
    /// not affected, and this never means there are none. Retry in about
    /// 30 seconds.
    SnapshotsUnavailable,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetUsersSnapshotsError,
    [
        "INVALID_SCOPE",
        "KEEP_CALM",
        "UPGRADE_REQUIRED",
        "USER_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
        "SNAPSHOTS_UNAVAILABLE",
    ]
);
