mod credentials;
mod snapshots;

pub use credentials::{
    GetDatabaseCertificateError, PostDatabaseCredentialsResetError,
    RedefineCredentialError,
};
pub use snapshots::{
    GetDatabaseSnapshotsError, GetDatabaseSnapshotsRestoreError,
    PostDatabaseSnapshotsError, PostDatabaseSnapshotsRestoreError,
};

use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `POST /databases`, returned by
/// [`Client::create_database`](crate::Client::create_database).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostDatabasesError {
    /// Provisioning failed, or the cluster response was incomplete.
    DatabaseCreationFailed,
    /// `type` is not one of `mongo`, `mysql`, `redis`, `postgres`.
    InvalidDatabaseType,
    /// `version` is not the current version of the chosen `type`, nor a
    /// prefix of it such as the major version.
    InvalidDatabaseVersion,
    /// The name fails the 1-32 character validation.
    InvalidName,
    /// The memory value is not permitted for this resource or plan.
    InvalidMemory,
    /// The account's available memory quota is insufficient for this
    /// resource.
    InsufficientMemory,
    /// No cluster was available to host the database.
    ClusterSelectionFailed,
    /// Provisioning is temporarily unavailable due to maintenance.
    ClusterMaintenanceTryLater,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The endpoint requires a higher plan than the account currently has.
    UpgradeRequired,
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
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostDatabasesError,
    [
        "DATABASE_CREATION_FAILED",
        "INVALID_DATABASE_TYPE",
        "INVALID_DATABASE_VERSION",
        "INVALID_NAME",
        "INVALID_MEMORY",
        "INSUFFICIENT_MEMORY",
        "CLUSTER_SELECTION_FAILED",
        "CLUSTER_MAINTENANCE_TRY_LATER",
        "INTERNAL_SERVER_ERROR",
        "UPGRADE_REQUIRED",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /databases/status`, returned by
/// [`WorkspaceResource::databases_status`](crate::resources::WorkspaceResource::databases_status)
/// and [`Client::all_database_status`](crate::Client::all_database_status).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetDatabasesStatusError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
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
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// The workspace does not exist or the caller is not in it.
    WorkspaceNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetDatabasesStatusError,
    [
        "DATABASE_NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PERMISSION_DENIED",
        "WORKSPACE_NOT_FOUND",
    ]
);

/// Error codes of `GET /databases/{database_id}`, returned by
/// [`DatabaseResource::info`](crate::resources::DatabaseResource::info).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetDatabaseError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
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
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetDatabaseError,
    [
        "DATABASE_NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `PATCH /databases/{database_id}`, returned by
/// [`DatabaseResource::edit`](crate::resources::DatabaseResource::edit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PatchDatabaseError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// The name fails the 1-32 character validation.
    InvalidName,
    /// The memory value is not permitted for this resource or plan.
    InvalidMemory,
    /// The account's available memory quota is insufficient for this
    /// resource.
    InsufficientMemory,
    /// Neither `name` nor `ram` was provided in the request body.
    NoUpdateData,
    /// A snapshot restore is currently running for this database;
    /// wait for it to finish.
    RestoreInProgress,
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
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// The database is being upgraded to a new version, and the request
    /// changed nothing. Try again in a few minutes.
    UpgradeInProgress,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PatchDatabaseError,
    [
        "DATABASE_NOT_FOUND",
        "INVALID_NAME",
        "INVALID_MEMORY",
        "INSUFFICIENT_MEMORY",
        "NO_UPDATE_DATA",
        "RESTORE_IN_PROGRESS",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PAYLOAD_TOO_LARGE",
        "PERMISSION_DENIED",
        "UPGRADE_IN_PROGRESS",
    ]
);

/// Error codes of `DELETE /databases/{database_id}`, returned by
/// [`DatabaseResource::delete`](crate::resources::DatabaseResource::delete).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteDatabaseError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// A snapshot restore is currently running for this database;
    /// wait for it to finish.
    RestoreInProgress,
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
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// The database is being upgraded to a new version, and the request
    /// changed nothing. Try again in a few minutes.
    UpgradeInProgress,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteDatabaseError,
    [
        "DATABASE_NOT_FOUND",
        "DELETE_FAILED",
        "RESTORE_IN_PROGRESS",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PERMISSION_DENIED",
        "UPGRADE_IN_PROGRESS",
    ]
);

/// Error codes of `POST /databases/{database_id}/start`, returned by
/// [`DatabaseResource::start`](crate::resources::DatabaseResource::start).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostDatabaseStartError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// A snapshot restore is currently running for this database;
    /// wait for it to finish.
    RestoreInProgress,
    /// The cluster rejected start or stop without a more specific reason.
    ActionFailed,
    /// The action was rejected because the container is already running.
    ContainerAlreadyStarted,
    /// The action was rejected because the container is already stopped.
    ContainerAlreadyStopped,
    /// The database container no longer exists on the cluster.
    ContainerNotFound,
    /// The node hosting the container has no disk space left.
    ContainerInsufficientDiskSpace,
    /// The container could not start because of a port conflict.
    ContainerNetworkConflict,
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
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostDatabaseStartError,
    [
        "DATABASE_NOT_FOUND",
        "RESTORE_IN_PROGRESS",
        "ACTION_FAILED",
        "CONTAINER_ALREADY_STARTED",
        "CONTAINER_ALREADY_STOPPED",
        "CONTAINER_NOT_FOUND",
        "CONTAINER_INSUFFICIENT_DISK_SPACE",
        "CONTAINER_NETWORK_CONFLICT",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `POST /databases/{database_id}/stop`, returned by
/// [`DatabaseResource::stop`](crate::resources::DatabaseResource::stop).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostDatabaseStopError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// A snapshot restore is currently running for this database;
    /// wait for it to finish.
    RestoreInProgress,
    /// The cluster rejected start or stop without a more specific reason.
    ActionFailed,
    /// The action was rejected because the container is already running.
    ContainerAlreadyStarted,
    /// The action was rejected because the container is already stopped.
    ContainerAlreadyStopped,
    /// The database container no longer exists on the cluster.
    ContainerNotFound,
    /// The node hosting the container has no disk space left.
    ContainerInsufficientDiskSpace,
    /// The container could not start because of a port conflict.
    ContainerNetworkConflict,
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
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostDatabaseStopError,
    [
        "DATABASE_NOT_FOUND",
        "RESTORE_IN_PROGRESS",
        "ACTION_FAILED",
        "CONTAINER_ALREADY_STARTED",
        "CONTAINER_ALREADY_STOPPED",
        "CONTAINER_NOT_FOUND",
        "CONTAINER_INSUFFICIENT_DISK_SPACE",
        "CONTAINER_NETWORK_CONFLICT",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /databases/{database_id}/status`, returned by
/// [`DatabaseResource::status`](crate::resources::DatabaseResource::status)
/// and
/// [`DatabaseResource::status_raw`](crate::resources::DatabaseResource::status_raw).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetDatabaseStatusError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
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
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// The workspace does not exist or the caller is not in it.
    WorkspaceNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetDatabaseStatusError,
    [
        "DATABASE_NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "PERMISSION_DENIED",
        "WORKSPACE_NOT_FOUND",
    ]
);

/// Error codes of `GET /databases/{database_id}/metrics`, returned by
/// [`DatabaseResource::metrics`](crate::resources::DatabaseResource::metrics)
/// and
/// [`DatabaseResource::metrics_range`](crate::resources::DatabaseResource::metrics_range).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetDatabaseMetricsError {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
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
    /// A query parameter is out of range (e.g. `range` must be `24h` or
    /// `7d`). The same request fails again.
    InvalidParameters,
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetDatabaseMetricsError,
    [
        "DATABASE_NOT_FOUND",
        "INTERNAL_SERVER_ERROR",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "KEEP_CALM",
        "INVALID_PARAMETERS",
        "PERMISSION_DENIED",
    ]
);
