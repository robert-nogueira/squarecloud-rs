use serde::{Deserialize, Serialize};

use super::ServiceErrorCode;

/// A raw, type-erased error code: the wire string exactly as the API sent
/// it.
///
/// `ErrorCode` appears in two places:
///
/// - As the payload of every code enum's `Unknown` variant, holding a
///   code that enum does not (yet) recognise.
/// - As the default type parameter of [`ApiError`](super::ApiError), so
///   code that composes calls to several routes can propagate everything as
///   plain `ApiError` via `?`.
///
/// It can be compared directly against any route's code enum or against
/// a string:
///
/// ```
/// use squarecloud::{ErrorCode, errors::GetObjectsInfoError};
///
/// let code = ErrorCode::from("OBJECT_NOT_FOUND");
/// assert!(code == GetObjectsInfoError::ObjectNotFound);
/// assert!(code == "OBJECT_NOT_FOUND");
/// ```
///
/// `ErrorCode` deliberately does **not** implement
/// [`ServiceErrorCode`]; see the trait docs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorCode(pub(crate) String);

impl ErrorCode {
    /// Returns the raw wire string (e.g. `"APP_NOT_FOUND"`).
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns `true` for the short-term rate-limit codes, `RATE_LIMITED`
    /// and `KEEP_CALM`. Wait before sending the request again.
    ///
    /// Quota codes such as `DAILY_SNAPSHOTS_LIMIT_REACHED` are not
    /// included: they only clear when the quota resets.
    pub fn is_rate_limited(&self) -> bool {
        matches!(self.as_str(), "RATE_LIMITED" | "KEEP_CALM")
    }

    /// Returns `true` when the same request can succeed if sent again
    /// later, unchanged: short-term rate limits, and the codes the API
    /// uses for a temporarily busy or unavailable service.
    ///
    /// Generic failures such as `INTERNAL_SERVER_ERROR` or `DELETE_FAILED`
    /// are not included, since a retry may repeat a side effect.
    /// `READ_FAILED` and `WRITE_FAILED` are: the API documents both as
    /// safe to retry.
    ///
    /// `RATE_LIMITED` is also what an IP gets after repeated invalid API
    /// keys; retrying with the same key keeps it blocked.
    pub fn is_retryable(&self) -> bool {
        // A code is listed only when some documentation says a route
        // answers it transiently: the OpenAPI spec, the API and Blob error
        // references or the changelog (UPLOAD_BUSY on POST /v2/apps and its
        // /commit, no longer sent since 2026-11-19 but kept for older
        // clusters). On the GitHub App deploy route the spec's 504 and 502
        // "try again" are VALIDATION_TIMEOUT and FAILED_TO_FETCH. A code
        // known only by name in the spec's global enum is not listed.
        self.is_rate_limited()
            || matches!(
                self.as_str(),
                "DATABASE_UNAVAILABLE"
                    | "UPLOAD_BUSY"
                    | "ANALYTICS_BUSY"
                    | "ENV_BUSY"
                    | "RESTORE_IN_PROGRESS"
                    | "SNAPSHOT_IN_PROGRESS"
                    | "CLUSTER_MAINTENANCE_TRY_LATER"
                    | "VALIDATION_TIMEOUT"
                    | "FAILED_TO_FETCH"
                    | "TOO_MANY_CONCURRENT_UPLOADS"
                    | "TOO_MANY_CONCURRENT_CHUNKS"
                    | "PRIVATE_STORAGE_UNAVAILABLE"
                    | "PUBLIC_STORAGE_UNAVAILABLE"
                    | "STORAGE_UNAVAILABLE"
                    | "OBJECT_BUSY"
                    | "READ_FAILED"
                    | "WRITE_FAILED"
                    | "SNAPSHOTS_UNAVAILABLE"
                    | "UPGRADE_IN_PROGRESS"
            )
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for ErrorCode {
    fn from(code: String) -> Self {
        ErrorCode(code)
    }
}

impl From<&str> for ErrorCode {
    fn from(code: &str) -> Self {
        ErrorCode(code.to_owned())
    }
}

impl PartialEq<str> for ErrorCode {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for ErrorCode {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl<C: ServiceErrorCode> PartialEq<C> for ErrorCode {
    fn eq(&self, other: &C) -> bool {
        self.0 == other.erase().0
    }
}

#[cfg(test)]
mod tests {
    use super::ErrorCode;
    use crate::http::errors::{
        DeleteAppEnvsError, DeleteAppError, DeleteDatabaseError,
        DeleteObjectsChunkedError, GetAppEnvsError, GetAppError,
        GetAppFileContentError, GetAppNetworkAnalyticsError,
        GetAppSnapshotsError, GetObjectsInfoError, PatchObjectsChunkedError,
        PostAppDeployGithubAppError, PostAppEnvsError, PostAppSnapshotsError,
        PostAppSnapshotsRestoreError, PostAppsError, PostDatabasesError,
        PutAppFileError, ServiceErrorCode,
    };

    #[test]
    fn compares_with_domain_enums_and_strings() {
        let code = ErrorCode::from("OBJECT_NOT_FOUND");
        assert!(code == GetObjectsInfoError::ObjectNotFound);
        assert!(code != GetObjectsInfoError::InvalidObject);
        assert!(code == "OBJECT_NOT_FOUND");
        assert!(code != PostAppEnvsError::TooManyEnvVars);
    }

    #[test]
    fn rate_limit_codes_are_rate_limited_and_retryable() {
        for code in [
            GetAppError::RateLimited.erase(),
            GetAppError::KeepCalm.erase(),
        ] {
            assert!(code.is_rate_limited(), "{code}");
            assert!(code.is_retryable(), "{code}");
        }
    }

    #[test]
    fn busy_and_unavailable_codes_are_retryable_only() {
        // Built from the catalogue, so a misspelled entry in the list
        // fails here instead of passing silently.
        let catalogued = [
            GetAppError::DatabaseUnavailable.erase(),
            PostAppsError::UploadBusy.erase(),
            GetAppNetworkAnalyticsError::AnalyticsBusy.erase(),
            DeleteAppEnvsError::EnvBusy.erase(),
            DeleteAppError::RestoreInProgress.erase(),
            PostAppSnapshotsRestoreError::SnapshotInProgress.erase(),
            PostDatabasesError::ClusterMaintenanceTryLater.erase(),
            PatchObjectsChunkedError::TooManyConcurrentUploads.erase(),
            DeleteObjectsChunkedError::TooManyConcurrentChunks.erase(),
            PatchObjectsChunkedError::PrivateStorageUnavailable.erase(),
            PatchObjectsChunkedError::PublicStorageUnavailable.erase(),
            GetObjectsInfoError::StorageUnavailable.erase(),
            GetObjectsInfoError::ObjectBusy.erase(),
            PostAppDeployGithubAppError::ValidationTimeout.erase(),
            PostAppDeployGithubAppError::FailedToFetch.erase(),
            GetAppFileContentError::ReadFailed.erase(),
            PutAppFileError::WriteFailed.erase(),
            GetAppEnvsError::ReadFailed.erase(),
            DeleteAppEnvsError::WriteFailed.erase(),
            GetAppSnapshotsError::SnapshotsUnavailable.erase(),
            DeleteDatabaseError::UpgradeInProgress.erase(),
        ];
        for code in &catalogued {
            assert!(code.is_retryable(), "{code}");
            assert!(!code.is_rate_limited(), "{code}");
        }
    }

    #[test]
    fn codes_without_a_documented_route_are_not_retryable() {
        // The two CLUSTER_* codes are known only by name in the spec's
        // global enum: no route documents them as transient.
        for code in
            ["CLUSTER_UNAVAILABLE", "CLUSTER_TIMEOUT", "SOME_FUTURE_CODE"]
        {
            let code = ErrorCode::from(code);
            assert!(!code.is_retryable(), "{code}");
            assert!(!code.is_rate_limited(), "{code}");
        }
    }

    #[test]
    fn permanent_and_quota_codes_are_not_retryable() {
        for code in [
            GetAppError::AppNotFound.erase(),
            GetAppError::InternalServerError.erase(),
            DeleteAppError::DeleteFailed.erase(),
            PostAppSnapshotsError::DailySnapshotsLimitReached.erase(),
            PostAppSnapshotsRestoreError::DailyRestoresLimitReached.erase(),
            PostAppSnapshotsRestoreError::ContainerTemporarilySuspended
                .erase(),
            DeleteAppEnvsError::EnvFileUnparseable.erase(),
        ] {
            assert!(!code.is_retryable(), "{code}");
            assert!(!code.is_rate_limited(), "{code}");
        }
    }

    #[test]
    fn compares_with_unknown_variants_by_wire_string() {
        let code = ErrorCode::from("APPLICATION_STOPPING");
        assert!(
            code == GetAppEnvsError::Unknown("APPLICATION_STOPPING".into())
        );
    }

    #[test]
    fn display_prints_raw_code() {
        assert_eq!(ErrorCode::from("KEEP_CALM").to_string(), "KEEP_CALM");
    }

    #[test]
    fn as_str_returns_raw_wire_string() {
        assert_eq!(ErrorCode::from("APP_NOT_FOUND").as_str(), "APP_NOT_FOUND");
    }

    /// `from_wire` (the internal parsing path) always hands `ServiceErrorCode`
    /// an owned `String` decoded from JSON, never a `&str`; if `From<String>`
    /// diverged from `From<&str>` (e.g. one trimmed whitespace and the other
    /// did not), a code would compare differently depending on which
    /// constructor happened to run.
    #[test]
    fn from_owned_string_matches_from_str_slice() {
        let owned = ErrorCode::from(String::from("RATE_LIMIT"));
        let borrowed = ErrorCode::from("RATE_LIMIT");
        assert_eq!(owned, borrowed);
    }

    /// Exercises `PartialEq<str>` specifically (not `PartialEq<&str>`):
    /// comparing against a dereferenced owned `String`, the way code
    /// holding a `String` it read from elsewhere (not a `&'static str`
    /// literal) would compare it without an explicit `.as_str()`.
    #[test]
    fn compares_against_a_dereferenced_owned_string() {
        let code = ErrorCode::from("OBJECT_NOT_FOUND");
        let owned = String::from("OBJECT_NOT_FOUND");
        assert!(code == *owned);
        let different = String::from("INVALID_OBJECT");
        assert!(code != *different);
    }

    #[test]
    fn serde_is_transparent() {
        let code: ErrorCode =
            serde_json::from_str(r#""SOME_CODE""#).expect("deserializes");
        assert_eq!(code, "SOME_CODE");
        assert_eq!(
            serde_json::to_string(&code).expect("serializes"),
            r#""SOME_CODE""#
        );
    }
}
