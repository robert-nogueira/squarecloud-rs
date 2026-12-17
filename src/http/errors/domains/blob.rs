use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes returned by blob storage operations
/// ([`BlobResource`](crate::resources::BlobResource)).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum BlobErrorCode {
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
    /// The list operation failed; retrying may succeed.
    ListFailed,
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
    /// `cache_control` is not `immutable`, `max-age=N` (60 to 31536000) or `no-cache`.
    InvalidObjectCacheControl,
    /// The metadata is not an object of string values, or passes 5 keys or 512 bytes.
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

impl_service_error_code!(BlobErrorCode);
