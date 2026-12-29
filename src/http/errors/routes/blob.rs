use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `POST /objects`, returned by
/// [`BlobResource::upload`](crate::resources::BlobResource::upload) and
/// [`BlobResource::upload_with`](crate::resources::BlobResource::upload_with).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostObjectsError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The provided file is missing or malformed.
    InvalidFile,
    /// The file extension is malformed or too long.
    InvalidFileType,
    /// Executables and installers are not accepted.
    BlockedFileType,
    /// A prefix rule does not allow this file extension.
    FileTypeNotAllowed,
    /// The request body has an unsupported content type.
    InvalidContentType,
    /// The file is smaller than 512 bytes.
    FileTooSmall,
    /// The file is over 100 MB, or over the size a prefix rule or the plan
    /// allows.
    FileTooLarge,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// An unexpected error occurred while processing the upload.
    UploadFailed,
    /// The account exceeded its storage quota; delete objects or
    /// upgrade the plan.
    StorageQuotaExceeded,
    /// Too many simultaneous uploads (max 4 in progress at a time per
    /// account).
    TooManyConcurrentUploads,
    /// Private storage is temporarily unavailable; retry.
    PrivateStorageUnavailable,
    /// Public storage is temporarily unavailable; retry.
    PublicStorageUnavailable,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// The upload token is bound to another prefix.
    PrefixNotAllowed,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostObjectsError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "INVALID_FILE",
        "INVALID_FILE_TYPE",
        "BLOCKED_FILE_TYPE",
        "FILE_TYPE_NOT_ALLOWED",
        "INVALID_CONTENT_TYPE",
        "FILE_TOO_SMALL",
        "FILE_TOO_LARGE",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "UPLOAD_FAILED",
        "STORAGE_QUOTA_EXCEEDED",
        "TOO_MANY_CONCURRENT_UPLOADS",
        "PRIVATE_STORAGE_UNAVAILABLE",
        "PUBLIC_STORAGE_UNAVAILABLE",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "PREFIX_NOT_ALLOWED",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `GET /objects`, returned by
/// [`BlobResource::list_with`](crate::resources::BlobResource::list_with) and
/// [`BlobResource::list`](crate::resources::BlobResource::list).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetObjectsError {
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The list operation failed; retrying may succeed.
    ListFailed,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetObjectsError,
    [
        "INVALID_OBJECT_PREFIX",
        "INVALID_CONTINUATION_TOKEN",
        "LIST_FAILED",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `DELETE /objects`, returned by
/// [`BlobResource::delete`](crate::resources::BlobResource::delete) and
/// [`BlobResource::delete_many`](crate::resources::BlobResource::delete_many).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteObjectsError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteObjectsError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `GET /objects/info`, returned by
/// [`BlobResource::info`](crate::resources::BlobResource::info).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetObjectsInfoError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetObjectsInfoError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `PATCH /objects`, returned by
/// [`BlobResource::update`](crate::resources::BlobResource::update).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PatchObjectsError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// Private storage is temporarily unavailable; retry.
    PrivateStorageUnavailable,
    /// Public storage is temporarily unavailable; retry.
    PublicStorageUnavailable,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PatchObjectsError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "PRIVATE_STORAGE_UNAVAILABLE",
        "PUBLIC_STORAGE_UNAVAILABLE",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `POST /objects/copy`, returned by
/// [`BlobResource::copy`](crate::resources::BlobResource::copy).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostObjectsCopyError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// A prefix rule does not allow this file extension.
    FileTypeNotAllowed,
    /// The file is over 100 MB, or over the size a prefix rule or the plan
    /// allows.
    FileTooLarge,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// The account exceeded its storage quota; delete objects or
    /// upgrade the plan.
    StorageQuotaExceeded,
    /// Private storage is temporarily unavailable; retry.
    PrivateStorageUnavailable,
    /// Public storage is temporarily unavailable; retry.
    PublicStorageUnavailable,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostObjectsCopyError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "FILE_TYPE_NOT_ALLOWED",
        "FILE_TOO_LARGE",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "STORAGE_QUOTA_EXCEEDED",
        "PRIVATE_STORAGE_UNAVAILABLE",
        "PUBLIC_STORAGE_UNAVAILABLE",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `GET /objects/download`, returned by
/// [`BlobResource::download_url`](crate::resources::BlobResource::download_url).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetObjectsDownloadError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The download link `expires` is outside 60 to 86400 seconds.
    InvalidDownloadExpires,
    /// The download `filename` is empty after removing invalid characters.
    InvalidFilename,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// `expires_in` is outside the allowed range.
    InvalidExpiresIn,
    /// `max_downloads` is outside 1 to 10000.
    InvalidMaxDownloads,
    /// The share password does not have 8 to 128 characters.
    InvalidPassword,
    /// The share id is malformed.
    InvalidShare,
    /// The share does not exist, expired or was already revoked.
    ShareNotFound,
    /// The account has 1000 active shares. Revoke some first.
    TooManyShares,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetObjectsDownloadError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "INVALID_DOWNLOAD_EXPIRES",
        "INVALID_FILENAME",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "INVALID_EXPIRES_IN",
        "INVALID_MAX_DOWNLOADS",
        "INVALID_PASSWORD",
        "INVALID_SHARE",
        "SHARE_NOT_FOUND",
        "TOO_MANY_SHARES",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `GET /account/stats`, returned by
/// [`BlobResource::stats`](crate::resources::BlobResource::stats).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAccountStatsError {
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAccountStatsError,
    [
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `POST /objects/chunked`, returned by
/// [`BlobResource::start_chunked`](crate::resources::BlobResource::start_chunked).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostObjectsChunkedError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The provided file is missing or malformed.
    InvalidFile,
    /// The file extension is malformed or too long.
    InvalidFileType,
    /// Executables and installers are not accepted.
    BlockedFileType,
    /// A prefix rule does not allow this file extension.
    FileTypeNotAllowed,
    /// The request body has an unsupported content type.
    InvalidContentType,
    /// The file is smaller than 512 bytes.
    FileTooSmall,
    /// The file is over 100 MB, or over the size a prefix rule or the plan
    /// allows.
    FileTooLarge,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// An unexpected error occurred while processing the upload.
    UploadFailed,
    /// The account exceeded its storage quota; delete objects or
    /// upgrade the plan.
    StorageQuotaExceeded,
    /// Too many simultaneous uploads (max 4 in progress at a time per
    /// account).
    TooManyConcurrentUploads,
    /// Private storage is temporarily unavailable; retry.
    PrivateStorageUnavailable,
    /// Public storage is temporarily unavailable; retry.
    PublicStorageUnavailable,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// The upload token is bound to another prefix.
    PrefixNotAllowed,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The chunked `upload` token is missing, malformed or not yours, or
    /// belongs to an upload that another upload token opened.
    InvalidUploadToken,
    /// The part number is not an integer from 1 to 2048.
    InvalidChunkPart,
    /// The part body is empty.
    EmptyChunk,
    /// A part has more than 32 MB.
    ChunkTooLarge,
    /// A part other than the last has less than 5 MB.
    ChunkTooSmall,
    /// A chunked upload was completed before any part was sent.
    NoChunksUploaded,
    /// The account has 32 open chunked uploads. Complete or abort one.
    TooManyOpenUploads,
    /// 6 parts are already in flight on this account. Retry the part when
    /// one finishes.
    TooManyConcurrentChunks,
    /// The chunked upload was completed, aborted or expired.
    UploadNotFound,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostObjectsChunkedError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "INVALID_FILE",
        "INVALID_FILE_TYPE",
        "BLOCKED_FILE_TYPE",
        "FILE_TYPE_NOT_ALLOWED",
        "INVALID_CONTENT_TYPE",
        "FILE_TOO_SMALL",
        "FILE_TOO_LARGE",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "UPLOAD_FAILED",
        "STORAGE_QUOTA_EXCEEDED",
        "TOO_MANY_CONCURRENT_UPLOADS",
        "PRIVATE_STORAGE_UNAVAILABLE",
        "PUBLIC_STORAGE_UNAVAILABLE",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "PREFIX_NOT_ALLOWED",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "INVALID_UPLOAD_TOKEN",
        "INVALID_CHUNK_PART",
        "EMPTY_CHUNK",
        "CHUNK_TOO_LARGE",
        "CHUNK_TOO_SMALL",
        "NO_CHUNKS_UPLOADED",
        "TOO_MANY_OPEN_UPLOADS",
        "TOO_MANY_CONCURRENT_CHUNKS",
        "UPLOAD_NOT_FOUND",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `PUT /objects/chunked`, returned by
/// [`BlobResource::upload_part`](crate::resources::BlobResource::upload_part).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PutObjectsChunkedError {
    /// The file is over 100 MB, or over the size a prefix rule or the plan
    /// allows.
    FileTooLarge,
    /// An unexpected error occurred while processing the upload.
    UploadFailed,
    /// The account exceeded its storage quota; delete objects or
    /// upgrade the plan.
    StorageQuotaExceeded,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The chunked `upload` token is missing, malformed or not yours, or
    /// belongs to an upload that another upload token opened.
    InvalidUploadToken,
    /// The part number is not an integer from 1 to 2048.
    InvalidChunkPart,
    /// The part body is empty.
    EmptyChunk,
    /// A part has more than 32 MB.
    ChunkTooLarge,
    /// A part other than the last has less than 5 MB.
    ChunkTooSmall,
    /// A chunked upload was completed before any part was sent.
    NoChunksUploaded,
    /// The account has 32 open chunked uploads. Complete or abort one.
    TooManyOpenUploads,
    /// 6 parts are already in flight on this account. Retry the part when
    /// one finishes.
    TooManyConcurrentChunks,
    /// The chunked upload was completed, aborted or expired.
    UploadNotFound,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PutObjectsChunkedError,
    [
        "FILE_TOO_LARGE",
        "UPLOAD_FAILED",
        "STORAGE_QUOTA_EXCEEDED",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_UPLOAD_TOKEN",
        "INVALID_CHUNK_PART",
        "EMPTY_CHUNK",
        "CHUNK_TOO_LARGE",
        "CHUNK_TOO_SMALL",
        "NO_CHUNKS_UPLOADED",
        "TOO_MANY_OPEN_UPLOADS",
        "TOO_MANY_CONCURRENT_CHUNKS",
        "UPLOAD_NOT_FOUND",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `GET /objects/chunked`, returned by
/// [`BlobResource::chunked_status`](crate::resources::BlobResource::chunked_status).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetObjectsChunkedError {
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The chunked `upload` token is missing, malformed or not yours, or
    /// belongs to an upload that another upload token opened.
    InvalidUploadToken,
    /// The part number is not an integer from 1 to 2048.
    InvalidChunkPart,
    /// The part body is empty.
    EmptyChunk,
    /// A part has more than 32 MB.
    ChunkTooLarge,
    /// A part other than the last has less than 5 MB.
    ChunkTooSmall,
    /// A chunked upload was completed before any part was sent.
    NoChunksUploaded,
    /// The account has 32 open chunked uploads. Complete or abort one.
    TooManyOpenUploads,
    /// 6 parts are already in flight on this account. Retry the part when
    /// one finishes.
    TooManyConcurrentChunks,
    /// The chunked upload was completed, aborted or expired.
    UploadNotFound,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetObjectsChunkedError,
    [
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_UPLOAD_TOKEN",
        "INVALID_CHUNK_PART",
        "EMPTY_CHUNK",
        "CHUNK_TOO_LARGE",
        "CHUNK_TOO_SMALL",
        "NO_CHUNKS_UPLOADED",
        "TOO_MANY_OPEN_UPLOADS",
        "TOO_MANY_CONCURRENT_CHUNKS",
        "UPLOAD_NOT_FOUND",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `PATCH /objects/chunked`, returned by
/// [`BlobResource::complete_chunked`](crate::resources::BlobResource::complete_chunked).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PatchObjectsChunkedError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The provided file is missing or malformed.
    InvalidFile,
    /// The file extension is malformed or too long.
    InvalidFileType,
    /// Executables and installers are not accepted.
    BlockedFileType,
    /// A prefix rule does not allow this file extension.
    FileTypeNotAllowed,
    /// The request body has an unsupported content type.
    InvalidContentType,
    /// The file is smaller than 512 bytes.
    FileTooSmall,
    /// The file is over 100 MB, or over the size a prefix rule or the plan
    /// allows.
    FileTooLarge,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// An unexpected error occurred while processing the upload.
    UploadFailed,
    /// The account exceeded its storage quota; delete objects or
    /// upgrade the plan.
    StorageQuotaExceeded,
    /// Too many simultaneous uploads (max 4 in progress at a time per
    /// account).
    TooManyConcurrentUploads,
    /// Private storage is temporarily unavailable; retry.
    PrivateStorageUnavailable,
    /// Public storage is temporarily unavailable; retry.
    PublicStorageUnavailable,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// The upload token is bound to another prefix.
    PrefixNotAllowed,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The chunked `upload` token is missing, malformed or not yours, or
    /// belongs to an upload that another upload token opened.
    InvalidUploadToken,
    /// The part number is not an integer from 1 to 2048.
    InvalidChunkPart,
    /// The part body is empty.
    EmptyChunk,
    /// A part has more than 32 MB.
    ChunkTooLarge,
    /// A part other than the last has less than 5 MB.
    ChunkTooSmall,
    /// A chunked upload was completed before any part was sent.
    NoChunksUploaded,
    /// The account has 32 open chunked uploads. Complete or abort one.
    TooManyOpenUploads,
    /// 6 parts are already in flight on this account. Retry the part when
    /// one finishes.
    TooManyConcurrentChunks,
    /// The chunked upload was completed, aborted or expired.
    UploadNotFound,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PatchObjectsChunkedError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "INVALID_FILE",
        "INVALID_FILE_TYPE",
        "BLOCKED_FILE_TYPE",
        "FILE_TYPE_NOT_ALLOWED",
        "INVALID_CONTENT_TYPE",
        "FILE_TOO_SMALL",
        "FILE_TOO_LARGE",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "UPLOAD_FAILED",
        "STORAGE_QUOTA_EXCEEDED",
        "TOO_MANY_CONCURRENT_UPLOADS",
        "PRIVATE_STORAGE_UNAVAILABLE",
        "PUBLIC_STORAGE_UNAVAILABLE",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "PREFIX_NOT_ALLOWED",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "INVALID_UPLOAD_TOKEN",
        "INVALID_CHUNK_PART",
        "EMPTY_CHUNK",
        "CHUNK_TOO_LARGE",
        "CHUNK_TOO_SMALL",
        "NO_CHUNKS_UPLOADED",
        "TOO_MANY_OPEN_UPLOADS",
        "TOO_MANY_CONCURRENT_CHUNKS",
        "UPLOAD_NOT_FOUND",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `DELETE /objects/chunked`, returned by
/// [`BlobResource::abort_chunked`](crate::resources::BlobResource::abort_chunked).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteObjectsChunkedError {
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The chunked `upload` token is missing, malformed or not yours, or
    /// belongs to an upload that another upload token opened.
    InvalidUploadToken,
    /// The part number is not an integer from 1 to 2048.
    InvalidChunkPart,
    /// The part body is empty.
    EmptyChunk,
    /// A part has more than 32 MB.
    ChunkTooLarge,
    /// A part other than the last has less than 5 MB.
    ChunkTooSmall,
    /// A chunked upload was completed before any part was sent.
    NoChunksUploaded,
    /// The account has 32 open chunked uploads. Complete or abort one.
    TooManyOpenUploads,
    /// 6 parts are already in flight on this account. Retry the part when
    /// one finishes.
    TooManyConcurrentChunks,
    /// The chunked upload was completed, aborted or expired.
    UploadNotFound,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteObjectsChunkedError,
    [
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_UPLOAD_TOKEN",
        "INVALID_CHUNK_PART",
        "EMPTY_CHUNK",
        "CHUNK_TOO_LARGE",
        "CHUNK_TOO_SMALL",
        "NO_CHUNKS_UPLOADED",
        "TOO_MANY_OPEN_UPLOADS",
        "TOO_MANY_CONCURRENT_CHUNKS",
        "UPLOAD_NOT_FOUND",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `GET /objects/chunked/open`, returned by
/// [`BlobResource::open_uploads`](crate::resources::BlobResource::open_uploads).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetObjectsChunkedOpenError {
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The chunked `upload` token is missing, malformed or not yours, or
    /// belongs to an upload that another upload token opened.
    InvalidUploadToken,
    /// The part number is not an integer from 1 to 2048.
    InvalidChunkPart,
    /// The part body is empty.
    EmptyChunk,
    /// A part has more than 32 MB.
    ChunkTooLarge,
    /// A part other than the last has less than 5 MB.
    ChunkTooSmall,
    /// A chunked upload was completed before any part was sent.
    NoChunksUploaded,
    /// The account has 32 open chunked uploads. Complete or abort one.
    TooManyOpenUploads,
    /// 6 parts are already in flight on this account. Retry the part when
    /// one finishes.
    TooManyConcurrentChunks,
    /// The chunked upload was completed, aborted or expired.
    UploadNotFound,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetObjectsChunkedOpenError,
    [
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_UPLOAD_TOKEN",
        "INVALID_CHUNK_PART",
        "EMPTY_CHUNK",
        "CHUNK_TOO_LARGE",
        "CHUNK_TOO_SMALL",
        "NO_CHUNKS_UPLOADED",
        "TOO_MANY_OPEN_UPLOADS",
        "TOO_MANY_CONCURRENT_CHUNKS",
        "UPLOAD_NOT_FOUND",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `GET /account/settings`, returned by
/// [`BlobResource::rules`](crate::resources::BlobResource::rules).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAccountSettingsError {
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAccountSettingsError,
    [
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `PUT /account/settings`, returned by
/// [`BlobResource::set_rules`](crate::resources::BlobResource::set_rules).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PutAccountSettingsError {
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The request changes no field.
    NothingToUpdate,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// The upload token options do not fit in a token. Shorten the
    /// metadata or the extension list.
    UploadTokenTooLarge,
    /// `rules` is not an array of objects.
    InvalidRules,
    /// More than 20 rules on Enterprise. On other plans, passing the plan's
    /// limit answers `UpgradeRequired`.
    TooManyRules,
    /// A rule prefix is malformed.
    InvalidRulePrefix,
    /// A rule prefix repeats another rule's.
    DuplicateRulePrefix,
    /// A rule's `private` is not a boolean.
    InvalidRulePrivate,
    /// A rule's `expire` is not a valid duration.
    InvalidRuleExpire,
    /// A rule's `max_size` is outside 512 bytes to 10 GiB.
    InvalidRuleMaxSize,
    /// A rule's `extensions` is not 1 to 50 lowercase extensions.
    InvalidRuleExtensions,
    /// A rule's `cache_control` is invalid.
    InvalidRuleCacheControl,
    /// A rule's `delete_after_days` is outside 1 to 3650.
    InvalidRuleDeleteAfter,
    /// An upload token's `max_size` is out of range.
    InvalidMaxSize,
    /// An upload token's `max_uses` is outside 1 to 100.
    InvalidMaxUses,
    /// An upload token's `allowed_extensions` is not 1 to 20 lowercase
    /// extensions.
    InvalidAllowedExtensions,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PutAccountSettingsError,
    [
        "INVALID_BODY",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "NOTHING_TO_UPDATE",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "UPLOAD_TOKEN_TOO_LARGE",
        "INVALID_RULES",
        "TOO_MANY_RULES",
        "INVALID_RULE_PREFIX",
        "DUPLICATE_RULE_PREFIX",
        "INVALID_RULE_PRIVATE",
        "INVALID_RULE_EXPIRE",
        "INVALID_RULE_MAX_SIZE",
        "INVALID_RULE_EXTENSIONS",
        "INVALID_RULE_CACHE_CONTROL",
        "INVALID_RULE_DELETE_AFTER",
        "INVALID_MAX_SIZE",
        "INVALID_MAX_USES",
        "INVALID_ALLOWED_EXTENSIONS",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `POST /upload-tokens`, returned by
/// [`BlobResource::create_upload_token`](crate::resources::BlobResource::create_upload_token).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostUploadTokensError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// A prefix rule does not allow this file extension.
    FileTypeNotAllowed,
    /// The file is over 100 MB, or over the size a prefix rule or the plan
    /// allows.
    FileTooLarge,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// The upload token is bound to another prefix.
    PrefixNotAllowed,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The download link `expires` is outside 60 to 86400 seconds.
    InvalidDownloadExpires,
    /// The download `filename` is empty after removing invalid characters.
    InvalidFilename,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// The upload token options do not fit in a token. Shorten the
    /// metadata or the extension list.
    UploadTokenTooLarge,
    /// `expires_in` is outside the allowed range.
    InvalidExpiresIn,
    /// `max_downloads` is outside 1 to 10000.
    InvalidMaxDownloads,
    /// The share password does not have 8 to 128 characters.
    InvalidPassword,
    /// The share id is malformed.
    InvalidShare,
    /// The share does not exist, expired or was already revoked.
    ShareNotFound,
    /// The account has 1000 active shares. Revoke some first.
    TooManyShares,
    /// `rules` is not an array of objects.
    InvalidRules,
    /// More than 20 rules on Enterprise. On other plans, passing the plan's
    /// limit answers `UpgradeRequired`.
    TooManyRules,
    /// A rule prefix is malformed.
    InvalidRulePrefix,
    /// A rule prefix repeats another rule's.
    DuplicateRulePrefix,
    /// A rule's `private` is not a boolean.
    InvalidRulePrivate,
    /// A rule's `expire` is not a valid duration.
    InvalidRuleExpire,
    /// A rule's `max_size` is outside 512 bytes to 10 GiB.
    InvalidRuleMaxSize,
    /// A rule's `extensions` is not 1 to 50 lowercase extensions.
    InvalidRuleExtensions,
    /// A rule's `cache_control` is invalid.
    InvalidRuleCacheControl,
    /// A rule's `delete_after_days` is outside 1 to 3650.
    InvalidRuleDeleteAfter,
    /// An upload token's `max_size` is out of range.
    InvalidMaxSize,
    /// An upload token's `max_uses` is outside 1 to 100.
    InvalidMaxUses,
    /// An upload token's `allowed_extensions` is not 1 to 20 lowercase
    /// extensions.
    InvalidAllowedExtensions,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostUploadTokensError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "FILE_TYPE_NOT_ALLOWED",
        "FILE_TOO_LARGE",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "PREFIX_NOT_ALLOWED",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "INVALID_DOWNLOAD_EXPIRES",
        "INVALID_FILENAME",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "UPLOAD_TOKEN_TOO_LARGE",
        "INVALID_EXPIRES_IN",
        "INVALID_MAX_DOWNLOADS",
        "INVALID_PASSWORD",
        "INVALID_SHARE",
        "SHARE_NOT_FOUND",
        "TOO_MANY_SHARES",
        "INVALID_RULES",
        "TOO_MANY_RULES",
        "INVALID_RULE_PREFIX",
        "DUPLICATE_RULE_PREFIX",
        "INVALID_RULE_PRIVATE",
        "INVALID_RULE_EXPIRE",
        "INVALID_RULE_MAX_SIZE",
        "INVALID_RULE_EXTENSIONS",
        "INVALID_RULE_CACHE_CONTROL",
        "INVALID_RULE_DELETE_AFTER",
        "INVALID_MAX_SIZE",
        "INVALID_MAX_USES",
        "INVALID_ALLOWED_EXTENSIONS",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `POST /shares`, returned by
/// [`BlobResource::create_share`](crate::resources::BlobResource::create_share).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostSharesError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The download link `expires` is outside 60 to 86400 seconds.
    InvalidDownloadExpires,
    /// The download `filename` is empty after removing invalid characters.
    InvalidFilename,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// `expires_in` is outside the allowed range.
    InvalidExpiresIn,
    /// `max_downloads` is outside 1 to 10000.
    InvalidMaxDownloads,
    /// The share password does not have 8 to 128 characters.
    InvalidPassword,
    /// The share id is malformed.
    InvalidShare,
    /// The share does not exist, expired or was already revoked.
    ShareNotFound,
    /// The account has 1000 active shares. Revoke some first.
    TooManyShares,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostSharesError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "INVALID_DOWNLOAD_EXPIRES",
        "INVALID_FILENAME",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "INVALID_EXPIRES_IN",
        "INVALID_MAX_DOWNLOADS",
        "INVALID_PASSWORD",
        "INVALID_SHARE",
        "SHARE_NOT_FOUND",
        "TOO_MANY_SHARES",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `GET /shares`, returned by
/// [`BlobResource::shares`](crate::resources::BlobResource::shares).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetSharesError {
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The download link `expires` is outside 60 to 86400 seconds.
    InvalidDownloadExpires,
    /// The download `filename` is empty after removing invalid characters.
    InvalidFilename,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// `expires_in` is outside the allowed range.
    InvalidExpiresIn,
    /// `max_downloads` is outside 1 to 10000.
    InvalidMaxDownloads,
    /// The share password does not have 8 to 128 characters.
    InvalidPassword,
    /// The share id is malformed.
    InvalidShare,
    /// The share does not exist, expired or was already revoked.
    ShareNotFound,
    /// The account has 1000 active shares. Revoke some first.
    TooManyShares,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetSharesError,
    [
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_DOWNLOAD_EXPIRES",
        "INVALID_FILENAME",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "INVALID_EXPIRES_IN",
        "INVALID_MAX_DOWNLOADS",
        "INVALID_PASSWORD",
        "INVALID_SHARE",
        "SHARE_NOT_FOUND",
        "TOO_MANY_SHARES",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `DELETE /shares`, returned by
/// [`BlobResource::revoke_share`](crate::resources::BlobResource::revoke_share).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteSharesError {
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The download link `expires` is outside 60 to 86400 seconds.
    InvalidDownloadExpires,
    /// The download `filename` is empty after removing invalid characters.
    InvalidFilename,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// `expires_in` is outside the allowed range.
    InvalidExpiresIn,
    /// `max_downloads` is outside 1 to 10000.
    InvalidMaxDownloads,
    /// The share password does not have 8 to 128 characters.
    InvalidPassword,
    /// The share id is malformed.
    InvalidShare,
    /// The share does not exist, expired or was already revoked.
    ShareNotFound,
    /// The account has 1000 active shares. Revoke some first.
    TooManyShares,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteSharesError,
    [
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_DOWNLOAD_EXPIRES",
        "INVALID_FILENAME",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "INVALID_EXPIRES_IN",
        "INVALID_MAX_DOWNLOADS",
        "INVALID_PASSWORD",
        "INVALID_SHARE",
        "SHARE_NOT_FOUND",
        "TOO_MANY_SHARES",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of `GET /s3/credentials`, returned by
/// [`BlobResource::s3_credentials`](crate::resources::BlobResource::s3_credentials).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetS3CredentialsError {
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// S3 credentials derive from an API key; a dashboard session cannot get
    /// them.
    ApiKeyRequired,
    /// The API key could not be verified.
    InvalidCredential,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetS3CredentialsError,
    [
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "API_KEY_REQUIRED",
        "INVALID_CREDENTIAL",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);

/// Error codes of
/// [`BlobResource::upload_large`](crate::resources::BlobResource::upload_large):
/// those of the six routes it calls (open, send a part, complete, status,
/// abort and the final read of the object).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum UploadLargeError {
    /// The provided object key is invalid: it must start with your own account
    /// ID prefix and contain no path traversal.
    InvalidObject,
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// `prefix` does not match the allowed pattern.
    InvalidObjectPrefix,
    /// `expire` is not a valid duration (1 hour to 1825 days).
    InvalidObjectExpire,
    /// The `security_hash` parameter is not a boolean.
    InvalidObjectSecurityHash,
    /// The `auto_download` parameter is not a boolean.
    InvalidStorageAutoDownload,
    /// The request body is missing or is not a valid JSON object.
    InvalidBody,
    /// The provided continuation token is invalid (must be a string up to 2048
    /// characters).
    InvalidContinuationToken,
    /// The provided file is missing or malformed.
    InvalidFile,
    /// The file extension is malformed or too long.
    InvalidFileType,
    /// Executables and installers are not accepted.
    BlockedFileType,
    /// A prefix rule does not allow this file extension.
    FileTypeNotAllowed,
    /// The request body has an unsupported content type.
    InvalidContentType,
    /// The file is smaller than 512 bytes.
    FileTooSmall,
    /// The file is over 100 MB, or over the size a prefix rule or the plan
    /// allows.
    FileTooLarge,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// An unexpected error occurred while processing the upload.
    UploadFailed,
    /// The account exceeded its storage quota; delete objects or
    /// upgrade the plan.
    StorageQuotaExceeded,
    /// Too many simultaneous uploads (max 4 in progress at a time per
    /// account).
    TooManyConcurrentUploads,
    /// Private storage is temporarily unavailable; retry.
    PrivateStorageUnavailable,
    /// Public storage is temporarily unavailable; retry.
    PublicStorageUnavailable,
    /// The account has no active plan, which this action needs.
    PermissionDenied,
    /// The API key is missing or invalid.
    AccessDenied,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The API key is restricted to specific applications and cannot
    /// reach Blob Storage.
    ResourceNotAllowed,
    /// The account is blocked from storing files.
    AccountBlocked,
    /// The requested option is not part of the plan.
    UpgradeRequired,
    /// The account request limit was reached, or the IP is temporarily
    /// blocked after repeated invalid credentials.
    RateLimited,
    /// The requested route does not exist.
    NotFound,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// `private` is not `true` or `false`.
    InvalidObjectPrivate,
    /// `overwrite` is not `true` or `false`.
    InvalidObjectOverwrite,
    /// `disposition` is not `inline` or `attachment`.
    InvalidObjectDisposition,
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or
    /// `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// `checksum_sha256` is not 64 lowercase hex characters.
    InvalidChecksum,
    /// The file does not match `checksum_sha256`. Nothing was stored.
    ChecksumMismatch,
    /// The upload token is bound to another prefix.
    PrefixNotAllowed,
    /// An object with this id exists and `overwrite` is `false`.
    ObjectAlreadyExists,
    /// The list `delimiter` is not `/`.
    InvalidDelimiter,
    /// The list `limit` is not an integer from 1 to 1000.
    InvalidLimit,
    /// Too many objects in one request (100 to delete, 50 to update).
    TooManyObjects,
    /// The request changes no field.
    NothingToUpdate,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// The copy failed. Retry.
    CopyFailed,
    /// The copy destination is malformed.
    InvalidDestination,
    /// The copy source and destination are the same object.
    SameObject,
    /// The chunked `upload` token is missing, malformed or not yours, or
    /// belongs to an upload that another upload token opened.
    InvalidUploadToken,
    /// The part number is not an integer from 1 to 2048.
    InvalidChunkPart,
    /// The part body is empty.
    EmptyChunk,
    /// A part has more than 32 MB.
    ChunkTooLarge,
    /// A part other than the last has less than 5 MB.
    ChunkTooSmall,
    /// A chunked upload was completed before any part was sent.
    NoChunksUploaded,
    /// The account has 32 open chunked uploads. Complete or abort one.
    TooManyOpenUploads,
    /// 6 parts are already in flight on this account. Retry the part when
    /// one finishes.
    TooManyConcurrentChunks,
    /// The chunked upload was completed, aborted or expired.
    UploadNotFound,
    /// The upload token has no uses left.
    UploadTokenUsed,
    /// An upload token was used on a route other than the uploads.
    UploadTokenNotAllowed,
    /// Storage is temporarily unavailable, for every account or, for a while,
    /// for one object. Retry.
    StorageUnavailable,
    /// The route does not exist.
    RouteNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    UploadLargeError,
    [
        "INVALID_OBJECT",
        "INVALID_OBJECT_NAME",
        "INVALID_OBJECT_PREFIX",
        "INVALID_OBJECT_EXPIRE",
        "INVALID_OBJECT_SECURITY_HASH",
        "INVALID_STORAGE_AUTO_DOWNLOAD",
        "INVALID_BODY",
        "INVALID_CONTINUATION_TOKEN",
        "INVALID_FILE",
        "INVALID_FILE_TYPE",
        "BLOCKED_FILE_TYPE",
        "FILE_TYPE_NOT_ALLOWED",
        "INVALID_CONTENT_TYPE",
        "FILE_TOO_SMALL",
        "FILE_TOO_LARGE",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "UPLOAD_FAILED",
        "STORAGE_QUOTA_EXCEEDED",
        "TOO_MANY_CONCURRENT_UPLOADS",
        "PRIVATE_STORAGE_UNAVAILABLE",
        "PUBLIC_STORAGE_UNAVAILABLE",
        "PERMISSION_DENIED",
        "ACCESS_DENIED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "ACCOUNT_BLOCKED",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "INVALID_OBJECT_PRIVATE",
        "INVALID_OBJECT_OVERWRITE",
        "INVALID_OBJECT_DISPOSITION",
        "INVALID_OBJECT_CACHE_CONTROL",
        "INVALID_OBJECT_METADATA",
        "INVALID_CHECKSUM",
        "CHECKSUM_MISMATCH",
        "PREFIX_NOT_ALLOWED",
        "OBJECT_ALREADY_EXISTS",
        "INVALID_DELIMITER",
        "INVALID_LIMIT",
        "TOO_MANY_OBJECTS",
        "NOTHING_TO_UPDATE",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
        "COPY_FAILED",
        "INVALID_DESTINATION",
        "SAME_OBJECT",
        "INVALID_UPLOAD_TOKEN",
        "INVALID_CHUNK_PART",
        "EMPTY_CHUNK",
        "CHUNK_TOO_LARGE",
        "CHUNK_TOO_SMALL",
        "NO_CHUNKS_UPLOADED",
        "TOO_MANY_OPEN_UPLOADS",
        "TOO_MANY_CONCURRENT_CHUNKS",
        "UPLOAD_NOT_FOUND",
        "UPLOAD_TOKEN_USED",
        "UPLOAD_TOKEN_NOT_ALLOWED",
        "STORAGE_UNAVAILABLE",
        "ROUTE_NOT_FOUND",
    ]
);
