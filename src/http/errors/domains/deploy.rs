use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes returned by deploy operations
/// ([`AppResource`](crate::resources::AppResource) deploy methods).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeployErrorCode {
    /// The API token in the `Authorization` header is invalid or revoked.
    InvalidAccessToken,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A dashboard session must sign in again before this action. API
    /// keys never get it.
    ReauthRequired,
    /// `repositoryName` or `repositoryBranch` is missing.
    MissingRequiredFields,
    /// The branch name is longer than 256 characters.
    InvalidBranchLength,
    /// The application already has a Git integration.
    GitAlreadyConfigured,
    /// The application has no GitHub App link to remove.
    GitNotConfigured,
    /// The branch does not exist in the repository.
    BranchNotFound,
    /// The caller's GitHub account is not connected, or must be
    /// reconnected.
    GithubNotConnected,
    /// The repository is not in a GitHub App installation the caller's
    /// account holds.
    RepositoryNotAvailable,
    /// The caller's GitHub account lacks write access to the repository.
    RepositoryPermissionRequired,
    /// The repository does not exist or cannot be seen.
    RepositoryNotFound,
    /// The repository and branch are already linked to another
    /// application, of any account.
    RepositoryBranchAlreadyConfigured,
    /// The repository could not be validated. Try again later.
    ValidationFailed,
    /// GitHub could not be reached to check the branch. Try again.
    FailedToFetch,
    /// The repository validation timed out. Try again.
    ValidationTimeout,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(DeployErrorCode);
