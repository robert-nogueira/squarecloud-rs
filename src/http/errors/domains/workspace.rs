use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes returned by workspace operations
/// ([`WorkspaceResource`](crate::resources::WorkspaceResource), creation,
/// listing and shared applications).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum WorkspaceErrorCode {
    /// The workspace does not exist or the caller is not the owner or a
    /// member.
    WorkspaceNotFound,
    /// The workspace could not be created.
    WorkspaceCreationFailed,
    /// The account already has the plan's maximum number of workspaces.
    WorkspaceLimitReached,
    /// The name fails the 1-32 character validation.
    InvalidName,
    /// `workspaceId` is missing.
    InvalidId,
    /// The caller is the workspace owner and must delete it instead of
    /// leaving.
    CannotLeaveOwner,
    /// The application is already shared into this workspace.
    AppAlreadyInWorkspace,
    /// The workspace already has 100 shared applications.
    ApplicationsLimitReached,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The endpoint requires a higher plan than the account currently has.
    UpgradeRequired,
    /// The API token in the `Authorization` header is invalid or revoked.
    InvalidAccessToken,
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
    /// The icon is not `{ name, color }` from the API's lists of names and
    /// colours.
    InvalidIcon,
    /// The update sets neither a name nor an icon.
    InvalidInput,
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

impl_service_error_code!(WorkspaceErrorCode);
