use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `GET /workspaces/members/code`, returned by
/// [`WorkspaceResource::get_invite_code`](crate::resources::WorkspaceResource::get_invite_code).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetWorkspaceMembersCodeError {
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
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetWorkspaceMembersCodeError,
    [
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
    ]
);

/// Error codes of `POST /workspaces/members`, returned by
/// [`WorkspaceResource::invite_member`](crate::resources::WorkspaceResource::invite_member)
/// and
/// [`WorkspaceResource::invite_member_until`](crate::resources::WorkspaceResource::invite_member_until).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostWorkspaceMembersError {
    /// The invited user is already a member of this workspace.
    MemberAlreadyAdded,
    /// The workspace already has the plan's maximum number of members.
    MembersLimitReached,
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
    /// A dashboard session must sign in again before this action. API
    /// keys never get it.
    ReauthRequired,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostWorkspaceMembersError,
    [
        "MEMBER_ALREADY_ADDED",
        "MEMBERS_LIMIT_REACHED",
        "CANNOT_INVITE_OWNER",
        "INVALID_CODE",
        "INVALID_GROUP",
        "SCOPE_NOT_GRANTABLE",
        "INVALID_ID",
        "WORKSPACE_NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
        "INVALID_EXPIRES_AT",
        "REAUTH_REQUIRED",
    ]
);

/// Error codes of `PATCH /workspaces/members`, returned by
/// [`WorkspaceResource::update_member`](crate::resources::WorkspaceResource::update_member)
/// and
/// [`WorkspaceResource::change_member_permissions`](crate::resources::WorkspaceResource::change_member_permissions).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PatchWorkspaceMembersError {
    /// `memberId` is missing.
    MemberNotFound,
    /// The caller tried to change their own role.
    CannotEditOwner,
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

impl_service_error_code!(
    PatchWorkspaceMembersError,
    [
        "MEMBER_NOT_FOUND",
        "CANNOT_EDIT_OWNER",
        "INVALID_GROUP",
        "SCOPE_NOT_GRANTABLE",
        "INVALID_ID",
        "WORKSPACE_NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
        "INVALID_EXPIRES_AT",
        "INVALID_INPUT",
        "REAUTH_REQUIRED",
    ]
);

/// Error codes of `DELETE /workspaces/members`, returned by
/// [`WorkspaceResource::remove_member`](crate::resources::WorkspaceResource::remove_member).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteWorkspaceMembersError {
    /// `memberId` is missing.
    MemberNotFound,
    /// `workspaceId` is missing.
    InvalidId,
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
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteWorkspaceMembersError,
    [
        "MEMBER_NOT_FOUND",
        "INVALID_ID",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
    ]
);
