use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Why one object failed inside a reply that succeeded: an entry of
/// [`BlobDeleteResult::failed`](crate::types::BlobDeleteResult::failed) or
/// a [`BlobUpdateResult`](crate::types::BlobUpdateResult).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum BlobItemError {
    /// `name` does not match the allowed pattern (1 to 128 characters:
    /// letters, digits, `_`, `.` and `-`).
    InvalidObjectName,
    /// The specified object does not exist.
    ObjectNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// Private storage is temporarily unavailable; retry.
    PrivateStorageUnavailable,
    /// Public storage is temporarily unavailable; retry.
    PublicStorageUnavailable,
    /// The API key lacks the scope this route requires (`blob:read` or
    /// `blob:write`).
    MissingScope,
    /// The metadata is not an object of string values, or passes 5 keys or 512
    /// bytes.
    InvalidObjectMetadata,
    /// In the `failed` list of a batch delete: another request is removing or
    /// replacing that object. Retry.
    ObjectBusy,
    /// In the results of an update: the object could not be made private and
    /// **is still public**. Retry.
    VisibilityChangeFailed,
    /// The update failed. Retry.
    UpdateFailed,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    BlobItemError,
    [
        "INVALID_OBJECT_NAME",
        "OBJECT_NOT_FOUND",
        "DELETE_FAILED",
        "PRIVATE_STORAGE_UNAVAILABLE",
        "PUBLIC_STORAGE_UNAVAILABLE",
        "MISSING_SCOPE",
        "INVALID_OBJECT_METADATA",
        "OBJECT_BUSY",
        "VISIBILITY_CHANGE_FAILED",
        "UPDATE_FAILED",
    ]
);

/// Why a snapshot restore failed, in
/// [`RestoreStatus::code`](crate::types::RestoreStatus::code): the codes the
/// restore routes of applications and databases answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum RestoreFailure {
    /// No snapshot exists at that ID and version for this resource.
    SnapshotNotFound,
    /// The cluster could not dispatch the restore.
    SnapshotRestoreFailed,
    /// Not a failure: the restore outlived the ~90 s response deadline and
    /// keeps running in the background. Follow it with `restore_status()`
    /// instead of restoring again.
    SnapshotRestoreProcessing,
    /// A snapshot of this resource is still being generated; retry once it
    /// finishes.
    SnapshotInProgress,
    /// A snapshot restore is already running on this resource; retry once
    /// it finishes.
    RestoreInProgress,
    /// The snapshot archive is damaged and cannot be restored.
    SnapshotCorrupt,
    /// The node restarted while the restore was running.
    RestoreInterrupted,
    /// The resource's container no longer exists on the cluster.
    ContainerNotFound,
    /// The node is under maintenance; retry in a few minutes.
    ClusterMaintenanceTryLater,
    /// The snapshot's engine does not match this database's `type`.
    SnapshotDatabaseMismatch,
    /// `snapshotId` is missing or malformed; pass the snapshot's `name`
    /// from the listing.
    InvalidSnapshotId,
    /// `versionId` does not match the expected S3 version-key format.
    InvalidVersionId,
    /// `snapshotId` or `versionId` is missing.
    MissingParameters,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// Square Shield suspended the application for a while; the restore
    /// was refused before any file changed. Try again later.
    ContainerTemporarilySuspended,
    /// The owner's restores for the last 24 hours are used up (as many as
    /// the plan's daily snapshots, applications and databases counted
    /// together). Retrying is useless until the window's first restore is
    /// 24 hours old.
    DailyRestoresLimitReached,
    /// The snapshot storage can't be reached right now. The snapshots are
    /// not affected, and this never means there are none. Retry in about
    /// 30 seconds.
    SnapshotsUnavailable,
    /// The database is being upgraded to a new version, and the request
    /// changed nothing. Try again in a few minutes.
    UpgradeInProgress,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    RestoreFailure,
    [
        "SNAPSHOT_NOT_FOUND",
        "SNAPSHOT_RESTORE_FAILED",
        "SNAPSHOT_RESTORE_PROCESSING",
        "SNAPSHOT_IN_PROGRESS",
        "RESTORE_IN_PROGRESS",
        "SNAPSHOT_CORRUPT",
        "RESTORE_INTERRUPTED",
        "CONTAINER_NOT_FOUND",
        "CLUSTER_MAINTENANCE_TRY_LATER",
        "SNAPSHOT_DATABASE_MISMATCH",
        "INVALID_SNAPSHOT_ID",
        "INVALID_VERSION_ID",
        "MISSING_PARAMETERS",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "DATABASE_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PAYLOAD_TOO_LARGE",
        "PERMISSION_DENIED",
        "CONTAINER_TEMPORARILY_SUSPENDED",
        "DAILY_RESTORES_LIMIT_REACHED",
        "SNAPSHOTS_UNAVAILABLE",
        "UPGRADE_IN_PROGRESS",
    ]
);
