use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `POST /workspaces/databases`, returned by
/// [`WorkspaceResource::add_database`](crate::resources::WorkspaceResource::add_database)
/// and
/// [`WorkspaceResource::add_databases`](crate::resources::WorkspaceResource::add_databases).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostWorkspaceDatabasesError {
    /// The workspace does not exist or the caller is not the owner or a
    /// member.
    WorkspaceNotFound,
    /// `workspaceId` is missing.
    InvalidId,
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
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// `databaseIds` is not a list of 1 to 20 database IDs, or it was sent
    /// together with `databaseId`.
    InvalidDatabaseIds,
    /// The database is already shared into this workspace.
    DatabaseAlreadyInWorkspace,
    /// The workspace already has 100 shared databases.
    DatabasesLimitReached,
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// A restricted API key lacks the database scopes that sharing the
    /// database would give the workspace members.
    ScopeNotGrantable,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostWorkspaceDatabasesError,
    [
        "WORKSPACE_NOT_FOUND",
        "INVALID_ID",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
        "INVALID_DATABASE_IDS",
        "DATABASE_ALREADY_IN_WORKSPACE",
        "DATABASES_LIMIT_REACHED",
        "DATABASE_NOT_FOUND",
        "SCOPE_NOT_GRANTABLE",
    ]
);

/// Error codes of `DELETE /workspaces/databases`, returned by
/// [`WorkspaceResource::remove_database`](crate::resources::WorkspaceResource::remove_database).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteWorkspaceDatabasesError {
    /// The workspace does not exist or the caller is not the owner or a
    /// member.
    WorkspaceNotFound,
    /// `workspaceId` is missing.
    InvalidId,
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
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteWorkspaceDatabasesError,
    [
        "WORKSPACE_NOT_FOUND",
        "INVALID_ID",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
        "DATABASE_NOT_FOUND",
    ]
);
