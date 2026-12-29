mod deploys;
mod envs;
mod files;
mod network;
mod snapshots;

pub use deploys::{
    DeleteAppDeployGithubAppError, GetAppCurrentDeploymentError,
    GetAppDeploymentsError, PostAppDeployGithubAppError,
    PostAppDeployWebhookError,
};
pub use envs::{
    DeleteAppEnvsError, GetAppEnvsError, PostAppEnvsError, PutAppEnvsError,
};
pub use files::{
    DeleteAppFileError, GetAppFileContentError, GetAppFilesError,
    PatchAppFileError, PutAppFileError,
};
pub use network::{
    GetAppNetworkAnalyticsError, GetAppNetworkDnsError,
    GetAppNetworkErrorsError, GetAppNetworkLogsError,
    GetAppNetworkOutboundError, GetAppNetworkPerformanceError,
    PostAppNetworkCustomError, PostAppNetworkPurgeCacheError,
};
pub use snapshots::{
    GetAppSnapshotsError, GetAppSnapshotsRestoreError, PostAppSnapshotsError,
    PostAppSnapshotsRestoreError,
};

use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `POST /apps`, returned by
/// [`Client::upload_app`](crate::Client::upload_app).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostAppsError {
    /// The provided file is missing or malformed.
    InvalidFile,
    /// The file name contains path separators, `..`, or control characters.
    InvalidFilename,
    /// The request body has an unsupported content type.
    InvalidContentType,
    /// The file exceeds the 100 MB per-file limit.
    FileTooLarge,
    /// The cluster did not return a usable response.
    EmptyResponse,
    /// An unexpected error occurred while processing the upload.
    UploadFailed,
    /// The client disconnected before the upload finished.
    UploadAborted,
    /// Too many uploads are being processed right now; retry in a moment.
    UploadBusy,
    /// The file failed to upload to storage; retry later.
    StorageUploadFailed,
    /// The account's available memory quota is insufficient for this
    /// resource.
    InsufficientMemory,
    /// No cluster was available to host the application.
    ClusterSelectionFailed,
    /// Application provisioning is temporarily unavailable due to maintenance.
    ClusterMaintenanceTryLater,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostAppsError,
    [
        "INVALID_FILE",
        "INVALID_FILENAME",
        "INVALID_CONTENT_TYPE",
        "FILE_TOO_LARGE",
        "EMPTY_RESPONSE",
        "UPLOAD_FAILED",
        "UPLOAD_ABORTED",
        "UPLOAD_BUSY",
        "STORAGE_UPLOAD_FAILED",
        "INSUFFICIENT_MEMORY",
        "CLUSTER_SELECTION_FAILED",
        "CLUSTER_MAINTENANCE_TRY_LATER",
        "KEEP_CALM",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/status`, returned by
/// [`WorkspaceResource::apps_status`](crate::resources::WorkspaceResource::apps_status)
/// and [`Client::all_apps_status`](crate::Client::all_apps_status).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppsStatusError {
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The workspace does not exist or the caller is not the owner or a
    /// member.
    WorkspaceNotFound,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppsStatusError,
    [
        "APP_NOT_FOUND",
        "WORKSPACE_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/domains`, returned by
/// [`Client::all_domains`](crate::Client::all_domains).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppsDomainsError {
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppsDomainsError,
    [
        "KEEP_CALM",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/load-balancers`, returned by
/// [`Client::load_balancers`](crate::Client::load_balancers).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppsLoadBalancersError {
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppsLoadBalancersError,
    [
        "KEEP_CALM",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/{app_id}`, returned by
/// [`AppResource::info`](crate::resources::AppResource::info).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppError {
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppError,
    [
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `DELETE /apps/{app_id}`, returned by
/// [`AppResource::delete`](crate::resources::AppResource::delete).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DeleteAppError {
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// A snapshot restore is currently running for this application;
    /// wait for it to finish.
    RestoreInProgress,
    /// The delete operation was rejected or failed.
    DeleteFailed,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    DeleteAppError,
    [
        "APP_NOT_FOUND",
        "RESTORE_IN_PROGRESS",
        "DELETE_FAILED",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/{app_id}/status`, returned by
/// [`AppResource::status`](crate::resources::AppResource::status) and
/// [`AppResource::status_raw`](crate::resources::AppResource::status_raw).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppStatusError {
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The workspace does not exist or the caller is not the owner or a
    /// member.
    WorkspaceNotFound,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppStatusError,
    [
        "APP_NOT_FOUND",
        "WORKSPACE_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/{app_id}/logs`, returned by
/// [`AppResource::logs`](crate::resources::AppResource::logs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppLogsError {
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppLogsError,
    [
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/{app_id}/metrics`, returned by
/// [`AppResource::metrics`](crate::resources::AppResource::metrics) and
/// [`AppResource::metrics_range`](crate::resources::AppResource::metrics_range).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppMetricsError {
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The application has less than 512 MB of RAM allocated and does not
    /// collect metrics.
    MetricsNotSupported,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A query parameter is out of range (e.g. `range` must be `24h` or
    /// `7d`). The same request fails again.
    InvalidParameters,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppMetricsError,
    [
        "APP_NOT_FOUND",
        "METRICS_NOT_SUPPORTED",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
        "INVALID_PARAMETERS",
    ]
);

/// Error codes of `GET /apps/{app_id}/realtime`, returned by
/// [`AppResource::realtime`](crate::resources::AppResource::realtime).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppRealtimeError {
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The caller already has 5 concurrent realtime connections open.
    RealtimeMaxConnections,
    /// The application already has 30 concurrent realtime connections open
    /// across all users.
    RealtimeMaxConnectionsApp,
    /// The realtime stream's container disappeared mid-connection (e.g. the
    /// application was stopped or deleted while streaming).
    ContainerNotFound,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppRealtimeError,
    [
        "APP_NOT_FOUND",
        "REALTIME_MAX_CONNECTIONS",
        "REALTIME_MAX_CONNECTIONS_APP",
        "CONTAINER_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `POST /apps/{app_id}/start`, returned by
/// [`AppResource::start`](crate::resources::AppResource::start).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostAppStartError {
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The cluster rejected the action, for example the application is already
    /// mid-deploy.
    ActionFailed,
    /// The action was rejected because the container is already running.
    ContainerAlreadyStarted,
    /// The action was rejected because the container is already stopped.
    ContainerAlreadyStopped,
    /// The container is temporarily suspended by the platform.
    ContainerTemporarilySuspended,
    /// The node hosting the container has no disk space left.
    ContainerInsufficientDiskSpace,
    /// The container could not start because of a port conflict.
    ContainerNetworkConflict,
    /// A snapshot restore is currently running for this application;
    /// wait for it to finish.
    RestoreInProgress,
    /// The realtime stream's container disappeared mid-connection (e.g. the
    /// application was stopped or deleted while streaming).
    ContainerNotFound,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostAppStartError,
    [
        "APP_NOT_FOUND",
        "ACTION_FAILED",
        "CONTAINER_ALREADY_STARTED",
        "CONTAINER_ALREADY_STOPPED",
        "CONTAINER_TEMPORARILY_SUSPENDED",
        "CONTAINER_INSUFFICIENT_DISK_SPACE",
        "CONTAINER_NETWORK_CONFLICT",
        "RESTORE_IN_PROGRESS",
        "CONTAINER_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `POST /apps/{app_id}/restart`, returned by
/// [`AppResource::restart`](crate::resources::AppResource::restart).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostAppRestartError {
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The cluster rejected the action, for example the application is already
    /// mid-deploy.
    ActionFailed,
    /// The action was rejected because the container is already running.
    ContainerAlreadyStarted,
    /// The action was rejected because the container is already stopped.
    ContainerAlreadyStopped,
    /// The container is temporarily suspended by the platform.
    ContainerTemporarilySuspended,
    /// The node hosting the container has no disk space left.
    ContainerInsufficientDiskSpace,
    /// The container could not start because of a port conflict.
    ContainerNetworkConflict,
    /// A snapshot restore is currently running for this application;
    /// wait for it to finish.
    RestoreInProgress,
    /// The realtime stream's container disappeared mid-connection (e.g. the
    /// application was stopped or deleted while streaming).
    ContainerNotFound,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostAppRestartError,
    [
        "APP_NOT_FOUND",
        "ACTION_FAILED",
        "CONTAINER_ALREADY_STARTED",
        "CONTAINER_ALREADY_STOPPED",
        "CONTAINER_TEMPORARILY_SUSPENDED",
        "CONTAINER_INSUFFICIENT_DISK_SPACE",
        "CONTAINER_NETWORK_CONFLICT",
        "RESTORE_IN_PROGRESS",
        "CONTAINER_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `POST /apps/{app_id}/stop`, returned by
/// [`AppResource::stop`](crate::resources::AppResource::stop).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostAppStopError {
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The cluster rejected the action, for example the application is already
    /// mid-deploy.
    ActionFailed,
    /// The action was rejected because the container is already running.
    ContainerAlreadyStarted,
    /// The action was rejected because the container is already stopped.
    ContainerAlreadyStopped,
    /// The container is temporarily suspended by the platform.
    ContainerTemporarilySuspended,
    /// The node hosting the container has no disk space left.
    ContainerInsufficientDiskSpace,
    /// The container could not start because of a port conflict.
    ContainerNetworkConflict,
    /// A snapshot restore is currently running for this application;
    /// wait for it to finish.
    RestoreInProgress,
    /// The realtime stream's container disappeared mid-connection (e.g. the
    /// application was stopped or deleted while streaming).
    ContainerNotFound,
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
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostAppStopError,
    [
        "APP_NOT_FOUND",
        "ACTION_FAILED",
        "CONTAINER_ALREADY_STARTED",
        "CONTAINER_ALREADY_STOPPED",
        "CONTAINER_TEMPORARILY_SUSPENDED",
        "CONTAINER_INSUFFICIENT_DISK_SPACE",
        "CONTAINER_NETWORK_CONFLICT",
        "RESTORE_IN_PROGRESS",
        "CONTAINER_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "KEEP_CALM",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `POST /apps/{app_id}/commit`, returned by
/// [`AppResource::commit_to`](crate::resources::AppResource::commit_to) and
/// [`AppResource::commit`](crate::resources::AppResource::commit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostAppCommitError {
    /// The provided file is missing or malformed.
    InvalidFile,
    /// The file name contains path separators, `..`, or control characters.
    InvalidFilename,
    /// The `path` value contains traversal or shell metacharacters.
    InvalidPath,
    /// The request body has an unsupported content type.
    InvalidContentType,
    /// The file exceeds the 100 MB per-file limit.
    FileTooLarge,
    /// The client disconnected before the upload finished.
    UploadAborted,
    /// Too many uploads are being processed right now; retry in a moment.
    UploadBusy,
    /// The file failed to upload to storage; retry later.
    StorageUploadFailed,
    /// The commit could not be applied.
    CommitFailed,
    /// Application provisioning is temporarily unavailable due to maintenance.
    ClusterMaintenanceTryLater,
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
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// The path is in a protected directory, or the caller's workspace role
    /// can't write that file.
    BlockedPath,
    /// A snapshot restore is running for this application; wait for it
    /// to finish.
    RestoreInProgress,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostAppCommitError,
    [
        "INVALID_FILE",
        "INVALID_FILENAME",
        "INVALID_PATH",
        "INVALID_CONTENT_TYPE",
        "FILE_TOO_LARGE",
        "UPLOAD_ABORTED",
        "UPLOAD_BUSY",
        "STORAGE_UPLOAD_FAILED",
        "COMMIT_FAILED",
        "CLUSTER_MAINTENANCE_TRY_LATER",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
        "BLOCKED_PATH",
        "RESTORE_IN_PROGRESS",
        "TWO_FACTOR_REQUIRED",
    ]
);
