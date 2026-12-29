use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `POST /workspaces/applications`, returned by
/// [`WorkspaceResource::add_app`](crate::resources::WorkspaceResource::add_app)
/// and
/// [`WorkspaceResource::add_apps`](crate::resources::WorkspaceResource::add_apps).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostWorkspaceApplicationsError {
    /// The workspace does not exist or the caller is not the owner or a
    /// member.
    WorkspaceNotFound,
    /// `workspaceId` is missing.
    InvalidId,
    /// The application is already shared into this workspace.
    AppAlreadyInWorkspace,
    /// The workspace already has 100 shared applications.
    ApplicationsLimitReached,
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
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// `appIds` is not a list of 1 to 20 application IDs, or it was sent
    /// together with `appId`.
    InvalidAppIds,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostWorkspaceApplicationsError,
    [
        "WORKSPACE_NOT_FOUND",
        "INVALID_ID",
        "APP_ALREADY_IN_WORKSPACE",
        "APPLICATIONS_LIMIT_REACHED",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
        "INVALID_APP_IDS",
    ]
);

/// Error codes of `DELETE /workspaces/applications`, returned by
/// [`WorkspaceResource::remove_app`](crate::resources::WorkspaceResource::remove_app).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteWorkspaceApplicationsError {
    /// The workspace does not exist or the caller is not the owner or a
    /// member.
    WorkspaceNotFound,
    /// `workspaceId` is missing.
    InvalidId,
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
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteWorkspaceApplicationsError,
    [
        "WORKSPACE_NOT_FOUND",
        "INVALID_ID",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
    ]
);
