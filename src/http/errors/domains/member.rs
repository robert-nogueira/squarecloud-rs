use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes returned by workspace member operations (invite codes,
/// invitations, removal, permissions).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum MemberErrorCode {
    /// `memberId` is missing.
    MemberNotFound,
    /// The invited user is already a member of this workspace.
    MemberAlreadyAdded,
    /// The workspace already has the plan's maximum number of members.
    MembersLimitReached,
    /// The caller tried to change their own role.
    CannotEditOwner,
    /// The invite code belongs to the caller, who already owns the workspace.
    CannotInviteOwner,
    /// The invite code is missing, malformed, or has expired.
    InvalidCode,
    /// `group` is not one of `view`, `manager`, `maintain`, `admin`.
    InvalidGroup,
    /// A restricted API key tried to grant a role with scopes it does not
    /// hold itself.
    ScopeNotGrantable,
    /// `workspaceId` is missing.
    InvalidId,
    /// The workspace does not exist or the caller is not the owner or a
    /// member.
    WorkspaceNotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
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
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// `expires_at` is not a valid date, is not in the future, or is more
    /// than 365 days ahead.
    InvalidExpiresAt,
    /// A field failed validation (e.g. `alerts` is not a boolean).
    InvalidInput,
    /// A dashboard session must sign in again before this action. API
    /// keys never get it.
    ReauthRequired,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(MemberErrorCode);
