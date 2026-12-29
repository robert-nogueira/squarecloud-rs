use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `GET /apps/{app_id}/files/content`, returned by
/// [`FileResource::read`](crate::resources::FileResource::read).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppFileContentError {
    /// The `path` value contains traversal or shell metacharacters.
    InvalidPath,
    /// No file exists at the given path.
    FileNotFound,
    /// The file is larger than the 10 MB the file manager reads. Writes
    /// over the limit answer `PAYLOAD_TOO_LARGE` instead.
    FileTooLarge,
    /// `encoding` is not `base64`.
    InvalidEncoding,
    /// The caller lacks permission for this resource (restricted file or plan
    /// gate).
    PermissionDenied,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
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
    /// The file or directory couldn't be read. Try again.
    ReadFailed,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppFileContentError,
    [
        "INVALID_PATH",
        "FILE_NOT_FOUND",
        "FILE_TOO_LARGE",
        "INVALID_ENCODING",
        "PERMISSION_DENIED",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "READ_FAILED",
    ]
);

/// Error codes of `GET /apps/{app_id}/files`, returned by
/// [`FileResource::all_files`](crate::resources::FileResource::all_files).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppFilesError {
    /// The `path` value contains traversal or shell metacharacters.
    InvalidPath,
    /// The requested path is on the platform's blocked-paths list.
    BlockedPath,
    /// No file exists at the given path.
    FileNotFound,
    /// The caller lacks permission for this resource (restricted file or plan
    /// gate).
    PermissionDenied,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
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
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppFilesError,
    [
        "INVALID_PATH",
        "BLOCKED_PATH",
        "FILE_NOT_FOUND",
        "PERMISSION_DENIED",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
    ]
);

/// Error codes of `PUT /apps/{app_id}/files`, returned by
/// [`FileResource::write`](crate::resources::FileResource::write) and
/// [`FileResource::write_bytes`](crate::resources::FileResource::write_bytes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PutAppFileError {
    /// The `path` value contains traversal or shell metacharacters.
    InvalidPath,
    /// The requested path is on the platform's blocked-paths list.
    BlockedPath,
    /// `content` is missing or not a string, byte array or `Buffer`
    /// object.
    InvalidContent,
    /// The parsed config update could not be persisted.
    SaveFailed,
    /// The `display_name` field parsed from a `squarecloud.app`/
    /// `squarecloud.config` write failed validation.
    InvalidDisplayName,
    /// The `description` field parsed from a `squarecloud.app`/
    /// `squarecloud.config` write failed validation.
    InvalidDescription,
    /// The memory value is not permitted for this resource or plan.
    InvalidMemory,
    /// The `autorestart` field parsed from a `squarecloud.app`/
    /// `squarecloud.config` write failed validation.
    InvalidAutorestart,
    /// The `subdomain` field parsed from a `squarecloud.app`/
    /// `squarecloud.config` write failed validation.
    InvalidSubdomain,
    /// The parsed config tried to set a subdomain the plan or account cannot
    /// use.
    CannotSetSubdomain,
    /// The caller lacks permission for this resource (restricted file or plan
    /// gate).
    PermissionDenied,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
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
    /// The file couldn't be written. Try again. When the reply carries a
    /// message, the configuration's settings were already applied: write
    /// the file again.
    WriteFailed,
    /// The written configuration of a website has no `SUBDOMAIN`. A website
    /// always keeps one, so set it back.
    SubdomainRequired,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PutAppFileError,
    [
        "INVALID_PATH",
        "BLOCKED_PATH",
        "INVALID_CONTENT",
        "SAVE_FAILED",
        "INVALID_DISPLAY_NAME",
        "INVALID_DESCRIPTION",
        "INVALID_MEMORY",
        "INVALID_AUTORESTART",
        "INVALID_SUBDOMAIN",
        "CANNOT_SET_SUBDOMAIN",
        "PERMISSION_DENIED",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PAYLOAD_TOO_LARGE",
        "WRITE_FAILED",
        "SUBDOMAIN_REQUIRED",
    ]
);

/// Error codes of `PATCH /apps/{app_id}/files`, returned by
/// [`FileResource::move_to`](crate::resources::FileResource::move_to).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PatchAppFileError {
    /// The `path` value contains traversal or shell metacharacters.
    InvalidPath,
    /// The cluster could not rename the file.
    RenameFailed,
    /// The caller lacks permission for this resource (restricted file or plan
    /// gate).
    PermissionDenied,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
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
    /// Something already exists at the destination of a move; nothing was
    /// renamed.
    DestinationExists,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PatchAppFileError,
    [
        "INVALID_PATH",
        "RENAME_FAILED",
        "PERMISSION_DENIED",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PAYLOAD_TOO_LARGE",
        "DESTINATION_EXISTS",
    ]
);

/// Error codes of `DELETE /apps/{app_id}/files`, returned by
/// [`FileResource::delete`](crate::resources::FileResource::delete).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteAppFileError {
    /// The `path` value contains traversal or shell metacharacters.
    InvalidPath,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// The caller lacks permission for this resource (restricted file or plan
    /// gate).
    PermissionDenied,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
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
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteAppFileError,
    [
        "INVALID_PATH",
        "DELETE_FAILED",
        "PERMISSION_DENIED",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PAYLOAD_TOO_LARGE",
    ]
);
