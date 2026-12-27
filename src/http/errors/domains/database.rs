use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes returned by database operations
/// ([`DatabaseResource`](crate::resources::DatabaseResource), including
/// credentials, creation and status listing).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DatabaseErrorCode {
    /// The database does not exist or is not owned by the caller.
    DatabaseNotFound,
    /// The database is stopped; start it before requesting credentials.
    DatabaseNotRunning,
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
    /// Neither `name` nor `ram` was provided in the request body.
    NoUpdateData,
    /// `reset` was not `"password"` or `"certificate"`.
    InvalidResetType,
    /// The credential rotation was rejected by the cluster.
    ResetFailed,
    /// The requested content could not be read from the cluster.
    ReadFailed,
    /// The delete operation was rejected or failed.
    DeleteFailed,
    /// A snapshot restore is currently running for this database;
    /// wait for it to finish.
    RestoreInProgress,
    /// The cluster rejected start or stop without a more specific reason.
    ActionFailed,
    /// The action was rejected because the container is already running.
    ContainerAlreadyStarted,
    /// The action was rejected because the container is already stopped.
    ContainerAlreadyStopped,
    /// The container is temporarily suspended by the platform.
    ContainerTemporarilySuspended,
    /// The database container no longer exists on the cluster.
    ContainerNotFound,
    /// The node hosting the container has no disk space left.
    ContainerInsufficientDiskSpace,
    /// The container could not start because of a port conflict.
    ContainerNetworkConflict,
    /// No cluster was available to host the database.
    ClusterSelectionFailed,
    /// Provisioning is temporarily unavailable due to maintenance.
    ClusterMaintenanceTryLater,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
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
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// A query parameter is out of range (e.g. `range` must be `24h` or
    /// `7d`). The same request fails again.
    InvalidParameters,
    /// The caller's workspace role doesn't allow this action on a shared
    /// database.
    PermissionDenied,
    /// The database is being upgraded to a new version, and the request
    /// changed nothing. Try again in a few minutes.
    UpgradeInProgress,
    /// The workspace does not exist or the caller is not in it.
    WorkspaceNotFound,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(DatabaseErrorCode);
