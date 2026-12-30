//! One error-code enum per route, listing the codes the route is
//! documented to answer; see [`ServiceErrorCode`](super::ServiceErrorCode).

mod apps;
mod blob;
mod databases;
mod service;
mod users;
mod workspaces;

pub use apps::{
    DeleteAppDeployGithubAppError, DeleteAppEnvsError, DeleteAppError,
    DeleteAppFileError, GetAppCurrentDeploymentError, GetAppDeploymentsError,
    GetAppEnvsError, GetAppError, GetAppFileContentError, GetAppFilesError,
    GetAppLogsError, GetAppMetricsError, GetAppNetworkAnalyticsError,
    GetAppNetworkDnsError, GetAppNetworkErrorsError, GetAppNetworkLogsError,
    GetAppNetworkOutboundError, GetAppNetworkPerformanceError,
    GetAppRealtimeError, GetAppSnapshotsError, GetAppSnapshotsRestoreError,
    GetAppStatusError, GetAppsDomainsError, GetAppsLoadBalancersError,
    GetAppsStatusError, PatchAppFileError, PostAppCommitError,
    PostAppDeployGithubAppError, PostAppDeployWebhookError, PostAppEnvsError,
    PostAppNetworkCustomError, PostAppNetworkPurgeCacheError,
    PostAppRestartError, PostAppSnapshotsError, PostAppSnapshotsRestoreError,
    PostAppStartError, PostAppStopError, PostAppsError, PutAppEnvsError,
    PutAppFileError,
};
pub use blob::{
    DeleteObjectsChunkedError, DeleteObjectsError, DeleteSharesError,
    GetAccountSettingsError, GetAccountStatsError, GetObjectsChunkedError,
    GetObjectsChunkedOpenError, GetObjectsDownloadError, GetObjectsError,
    GetObjectsInfoError, GetS3CredentialsError, GetSharesError,
    PatchObjectsChunkedError, PatchObjectsError, PostObjectsChunkedError,
    PostObjectsCopyError, PostObjectsError, PostSharesError,
    PostUploadTokensError, PutAccountSettingsError, PutObjectsChunkedError,
    UploadLargeError,
};
pub use databases::{
    DeleteDatabaseError, GetDatabaseCertificateError, GetDatabaseError,
    GetDatabaseMetricsError, GetDatabaseSnapshotsError,
    GetDatabaseSnapshotsRestoreError, GetDatabaseStatusError,
    GetDatabasesStatusError, PatchDatabaseError,
    PostDatabaseCredentialsResetError, PostDatabaseSnapshotsError,
    PostDatabaseSnapshotsRestoreError, PostDatabaseStartError,
    PostDatabaseStopError, PostDatabasesError, RedefineCredentialError,
};
pub use service::GetServiceStatusError;
pub use users::{GetUsersMeError, GetUsersSnapshotsError};
pub use workspaces::{
    DeleteWorkspaceApplicationsError, DeleteWorkspaceDatabasesError,
    DeleteWorkspaceMembersError, DeleteWorkspacesError,
    DeleteWorkspacesLeaveError, GetWorkspaceError,
    GetWorkspaceMembersCodeError, GetWorkspacesError,
    PatchWorkspaceMembersError, PatchWorkspacesError,
    PostWorkspaceApplicationsError, PostWorkspaceDatabasesError,
    PostWorkspaceMembersError, PostWorkspacesError,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::errors::{
        BlobItemError, ErrorCode, RestoreFailure, ServiceErrorCode,
    };

    /// Every listed code parses into a named variant that serializes back
    /// to the same string, and none is listed twice. A code another enum
    /// lists that this one parses into a variant must be in this one's list
    /// too, so a variant left out of the list is caught when the code is
    /// shared.
    fn check<C: ServiceErrorCode>(every: &[&str]) {
        assert!(!C::CODES.is_empty(), "{} lists no codes", C::NAME);
        for (i, code) in C::CODES.iter().enumerate() {
            let parsed = C::from_wire((*code).to_owned());
            assert!(!parsed.is_unknown(), "{}: {code} is Unknown", C::NAME);
            assert_eq!(parsed.erase().as_str(), *code, "{}", C::NAME);
            assert!(
                !C::CODES[..i].contains(code),
                "{}: {code} twice",
                C::NAME
            );
        }
        for code in every {
            if !C::from_wire((*code).to_owned()).is_unknown() {
                assert!(
                    C::CODES.contains(code),
                    "{}: {code} unlisted",
                    C::NAME
                );
            }
        }
    }

    #[test]
    fn every_route_enum_lists_exactly_its_variants() {
        let mut every: Vec<&str> = Vec::new();
        every.extend_from_slice(GetAppDeploymentsError::CODES);
        every.extend_from_slice(GetAppCurrentDeploymentError::CODES);
        every.extend_from_slice(PostAppDeployWebhookError::CODES);
        every.extend_from_slice(PostAppDeployGithubAppError::CODES);
        every.extend_from_slice(DeleteAppDeployGithubAppError::CODES);
        every.extend_from_slice(GetAppEnvsError::CODES);
        every.extend_from_slice(PostAppEnvsError::CODES);
        every.extend_from_slice(PutAppEnvsError::CODES);
        every.extend_from_slice(DeleteAppEnvsError::CODES);
        every.extend_from_slice(GetAppFileContentError::CODES);
        every.extend_from_slice(GetAppFilesError::CODES);
        every.extend_from_slice(PutAppFileError::CODES);
        every.extend_from_slice(PatchAppFileError::CODES);
        every.extend_from_slice(DeleteAppFileError::CODES);
        every.extend_from_slice(PostAppsError::CODES);
        every.extend_from_slice(GetAppsStatusError::CODES);
        every.extend_from_slice(GetAppsDomainsError::CODES);
        every.extend_from_slice(GetAppsLoadBalancersError::CODES);
        every.extend_from_slice(GetAppError::CODES);
        every.extend_from_slice(DeleteAppError::CODES);
        every.extend_from_slice(GetAppStatusError::CODES);
        every.extend_from_slice(GetAppLogsError::CODES);
        every.extend_from_slice(GetAppMetricsError::CODES);
        every.extend_from_slice(GetAppRealtimeError::CODES);
        every.extend_from_slice(PostAppStartError::CODES);
        every.extend_from_slice(PostAppRestartError::CODES);
        every.extend_from_slice(PostAppStopError::CODES);
        every.extend_from_slice(PostAppCommitError::CODES);
        every.extend_from_slice(GetAppNetworkDnsError::CODES);
        every.extend_from_slice(GetAppNetworkAnalyticsError::CODES);
        every.extend_from_slice(PostAppNetworkCustomError::CODES);
        every.extend_from_slice(PostAppNetworkPurgeCacheError::CODES);
        every.extend_from_slice(GetAppNetworkOutboundError::CODES);
        every.extend_from_slice(GetAppNetworkLogsError::CODES);
        every.extend_from_slice(GetAppNetworkErrorsError::CODES);
        every.extend_from_slice(GetAppNetworkPerformanceError::CODES);
        every.extend_from_slice(GetAppSnapshotsError::CODES);
        every.extend_from_slice(PostAppSnapshotsError::CODES);
        every.extend_from_slice(PostAppSnapshotsRestoreError::CODES);
        every.extend_from_slice(GetAppSnapshotsRestoreError::CODES);
        every.extend_from_slice(PostObjectsError::CODES);
        every.extend_from_slice(GetObjectsError::CODES);
        every.extend_from_slice(DeleteObjectsError::CODES);
        every.extend_from_slice(GetObjectsInfoError::CODES);
        every.extend_from_slice(PatchObjectsError::CODES);
        every.extend_from_slice(PostObjectsCopyError::CODES);
        every.extend_from_slice(GetObjectsDownloadError::CODES);
        every.extend_from_slice(GetAccountStatsError::CODES);
        every.extend_from_slice(PostObjectsChunkedError::CODES);
        every.extend_from_slice(PutObjectsChunkedError::CODES);
        every.extend_from_slice(GetObjectsChunkedError::CODES);
        every.extend_from_slice(PatchObjectsChunkedError::CODES);
        every.extend_from_slice(DeleteObjectsChunkedError::CODES);
        every.extend_from_slice(GetObjectsChunkedOpenError::CODES);
        every.extend_from_slice(GetAccountSettingsError::CODES);
        every.extend_from_slice(PutAccountSettingsError::CODES);
        every.extend_from_slice(PostUploadTokensError::CODES);
        every.extend_from_slice(PostSharesError::CODES);
        every.extend_from_slice(GetSharesError::CODES);
        every.extend_from_slice(DeleteSharesError::CODES);
        every.extend_from_slice(GetS3CredentialsError::CODES);
        every.extend_from_slice(UploadLargeError::CODES);
        every.extend_from_slice(GetDatabaseCertificateError::CODES);
        every.extend_from_slice(PostDatabaseCredentialsResetError::CODES);
        every.extend_from_slice(RedefineCredentialError::CODES);
        every.extend_from_slice(PostDatabasesError::CODES);
        every.extend_from_slice(GetDatabasesStatusError::CODES);
        every.extend_from_slice(GetDatabaseError::CODES);
        every.extend_from_slice(PatchDatabaseError::CODES);
        every.extend_from_slice(DeleteDatabaseError::CODES);
        every.extend_from_slice(PostDatabaseStartError::CODES);
        every.extend_from_slice(PostDatabaseStopError::CODES);
        every.extend_from_slice(GetDatabaseStatusError::CODES);
        every.extend_from_slice(GetDatabaseMetricsError::CODES);
        every.extend_from_slice(GetDatabaseSnapshotsError::CODES);
        every.extend_from_slice(PostDatabaseSnapshotsError::CODES);
        every.extend_from_slice(PostDatabaseSnapshotsRestoreError::CODES);
        every.extend_from_slice(GetDatabaseSnapshotsRestoreError::CODES);
        every.extend_from_slice(GetServiceStatusError::CODES);
        every.extend_from_slice(GetUsersMeError::CODES);
        every.extend_from_slice(GetUsersSnapshotsError::CODES);
        every.extend_from_slice(PostWorkspaceApplicationsError::CODES);
        every.extend_from_slice(DeleteWorkspaceApplicationsError::CODES);
        every.extend_from_slice(PostWorkspaceDatabasesError::CODES);
        every.extend_from_slice(DeleteWorkspaceDatabasesError::CODES);
        every.extend_from_slice(GetWorkspaceMembersCodeError::CODES);
        every.extend_from_slice(PostWorkspaceMembersError::CODES);
        every.extend_from_slice(PatchWorkspaceMembersError::CODES);
        every.extend_from_slice(DeleteWorkspaceMembersError::CODES);
        every.extend_from_slice(GetWorkspacesError::CODES);
        every.extend_from_slice(PostWorkspacesError::CODES);
        every.extend_from_slice(PatchWorkspacesError::CODES);
        every.extend_from_slice(DeleteWorkspacesError::CODES);
        every.extend_from_slice(GetWorkspaceError::CODES);
        every.extend_from_slice(DeleteWorkspacesLeaveError::CODES);
        every.extend_from_slice(BlobItemError::CODES);
        every.extend_from_slice(RestoreFailure::CODES);

        check::<GetAppDeploymentsError>(&every);
        check::<GetAppCurrentDeploymentError>(&every);
        check::<PostAppDeployWebhookError>(&every);
        check::<PostAppDeployGithubAppError>(&every);
        check::<DeleteAppDeployGithubAppError>(&every);
        check::<GetAppEnvsError>(&every);
        check::<PostAppEnvsError>(&every);
        check::<PutAppEnvsError>(&every);
        check::<DeleteAppEnvsError>(&every);
        check::<GetAppFileContentError>(&every);
        check::<GetAppFilesError>(&every);
        check::<PutAppFileError>(&every);
        check::<PatchAppFileError>(&every);
        check::<DeleteAppFileError>(&every);
        check::<PostAppsError>(&every);
        check::<GetAppsStatusError>(&every);
        check::<GetAppsDomainsError>(&every);
        check::<GetAppsLoadBalancersError>(&every);
        check::<GetAppError>(&every);
        check::<DeleteAppError>(&every);
        check::<GetAppStatusError>(&every);
        check::<GetAppLogsError>(&every);
        check::<GetAppMetricsError>(&every);
        check::<GetAppRealtimeError>(&every);
        check::<PostAppStartError>(&every);
        check::<PostAppRestartError>(&every);
        check::<PostAppStopError>(&every);
        check::<PostAppCommitError>(&every);
        check::<GetAppNetworkDnsError>(&every);
        check::<GetAppNetworkAnalyticsError>(&every);
        check::<PostAppNetworkCustomError>(&every);
        check::<PostAppNetworkPurgeCacheError>(&every);
        check::<GetAppNetworkOutboundError>(&every);
        check::<GetAppNetworkLogsError>(&every);
        check::<GetAppNetworkErrorsError>(&every);
        check::<GetAppNetworkPerformanceError>(&every);
        check::<GetAppSnapshotsError>(&every);
        check::<PostAppSnapshotsError>(&every);
        check::<PostAppSnapshotsRestoreError>(&every);
        check::<GetAppSnapshotsRestoreError>(&every);
        check::<PostObjectsError>(&every);
        check::<GetObjectsError>(&every);
        check::<DeleteObjectsError>(&every);
        check::<GetObjectsInfoError>(&every);
        check::<PatchObjectsError>(&every);
        check::<PostObjectsCopyError>(&every);
        check::<GetObjectsDownloadError>(&every);
        check::<GetAccountStatsError>(&every);
        check::<PostObjectsChunkedError>(&every);
        check::<PutObjectsChunkedError>(&every);
        check::<GetObjectsChunkedError>(&every);
        check::<PatchObjectsChunkedError>(&every);
        check::<DeleteObjectsChunkedError>(&every);
        check::<GetObjectsChunkedOpenError>(&every);
        check::<GetAccountSettingsError>(&every);
        check::<PutAccountSettingsError>(&every);
        check::<PostUploadTokensError>(&every);
        check::<PostSharesError>(&every);
        check::<GetSharesError>(&every);
        check::<DeleteSharesError>(&every);
        check::<GetS3CredentialsError>(&every);
        check::<UploadLargeError>(&every);
        check::<GetDatabaseCertificateError>(&every);
        check::<PostDatabaseCredentialsResetError>(&every);
        check::<RedefineCredentialError>(&every);
        check::<PostDatabasesError>(&every);
        check::<GetDatabasesStatusError>(&every);
        check::<GetDatabaseError>(&every);
        check::<PatchDatabaseError>(&every);
        check::<DeleteDatabaseError>(&every);
        check::<PostDatabaseStartError>(&every);
        check::<PostDatabaseStopError>(&every);
        check::<GetDatabaseStatusError>(&every);
        check::<GetDatabaseMetricsError>(&every);
        check::<GetDatabaseSnapshotsError>(&every);
        check::<PostDatabaseSnapshotsError>(&every);
        check::<PostDatabaseSnapshotsRestoreError>(&every);
        check::<GetDatabaseSnapshotsRestoreError>(&every);
        check::<GetServiceStatusError>(&every);
        check::<GetUsersMeError>(&every);
        check::<GetUsersSnapshotsError>(&every);
        check::<PostWorkspaceApplicationsError>(&every);
        check::<DeleteWorkspaceApplicationsError>(&every);
        check::<PostWorkspaceDatabasesError>(&every);
        check::<DeleteWorkspaceDatabasesError>(&every);
        check::<GetWorkspaceMembersCodeError>(&every);
        check::<PostWorkspaceMembersError>(&every);
        check::<PatchWorkspaceMembersError>(&every);
        check::<DeleteWorkspaceMembersError>(&every);
        check::<GetWorkspacesError>(&every);
        check::<PostWorkspacesError>(&every);
        check::<PatchWorkspacesError>(&every);
        check::<DeleteWorkspacesError>(&every);
        check::<GetWorkspaceError>(&every);
        check::<DeleteWorkspacesLeaveError>(&every);
        check::<BlobItemError>(&every);
        check::<RestoreFailure>(&every);
    }

    #[test]
    fn a_code_not_listed_for_the_route_is_unknown() {
        let code = GetAppEnvsError::from_wire("ENV_BUSY".to_owned());
        assert!(code.is_unknown());
        assert_eq!(code.erase().as_str(), "ENV_BUSY");
        assert!(code.is_retryable());
    }

    #[test]
    fn retryable_codes_documented_per_method_are_classified() {
        // start, restart, stop and delete
        for code in [
            PostAppStartError::RestoreInProgress,
            PostAppStartError::KeepCalm,
            PostAppStartError::RateLimited,
            PostAppStartError::DatabaseUnavailable,
        ] {
            assert!(code.is_retryable(), "{code:?}");
        }
        for code in [
            PostAppRestartError::RestoreInProgress,
            PostAppRestartError::KeepCalm,
            PostAppRestartError::RateLimited,
            PostAppRestartError::DatabaseUnavailable,
        ] {
            assert!(code.is_retryable(), "{code:?}");
        }
        for code in [
            PostAppStopError::RestoreInProgress,
            PostAppStopError::KeepCalm,
            PostAppStopError::RateLimited,
            PostAppStopError::DatabaseUnavailable,
        ] {
            assert!(code.is_retryable(), "{code:?}");
        }
        for code in [
            DeleteAppError::RestoreInProgress,
            DeleteAppError::KeepCalm,
            DeleteAppError::RateLimited,
            DeleteAppError::DatabaseUnavailable,
        ] {
            assert!(code.is_retryable(), "{code:?}");
        }
        // upload_app and commit
        for code in [
            PostAppsError::UploadBusy,
            PostAppsError::KeepCalm,
            PostAppsError::RateLimited,
            PostAppsError::DatabaseUnavailable,
            PostAppsError::ClusterMaintenanceTryLater,
        ] {
            assert!(code.is_retryable(), "{code:?}");
        }
        for code in [
            PostAppCommitError::UploadBusy,
            PostAppCommitError::KeepCalm,
            PostAppCommitError::RateLimited,
            PostAppCommitError::DatabaseUnavailable,
        ] {
            assert!(code.is_retryable(), "{code:?}");
        }
        // upsert_envs, overwrite_envs and delete_envs
        for code in [
            PostAppEnvsError::EnvBusy,
            PostAppEnvsError::ReadFailed,
            PostAppEnvsError::WriteFailed,
            PostAppEnvsError::RateLimited,
            PostAppEnvsError::DatabaseUnavailable,
        ] {
            assert!(code.is_retryable(), "{code:?}");
        }
        for code in [
            PutAppEnvsError::EnvBusy,
            PutAppEnvsError::ReadFailed,
            PutAppEnvsError::WriteFailed,
            PutAppEnvsError::RateLimited,
            PutAppEnvsError::DatabaseUnavailable,
        ] {
            assert!(code.is_retryable(), "{code:?}");
        }
        for code in [
            DeleteAppEnvsError::EnvBusy,
            DeleteAppEnvsError::ReadFailed,
            DeleteAppEnvsError::WriteFailed,
            DeleteAppEnvsError::RateLimited,
            DeleteAppEnvsError::DatabaseUnavailable,
        ] {
            assert!(code.is_retryable(), "{code:?}");
        }
    }

    #[test]
    fn state_and_failure_codes_documented_per_method_stay_definitive() {
        for code in [
            PostAppStartError::ActionFailed,
            PostAppStartError::ContainerAlreadyStarted,
            PostAppStartError::ContainerNotFound,
        ] {
            assert!(!code.is_retryable(), "{code:?}");
        }
        assert!(!PostAppRestartError::ActionFailed.is_retryable());
        assert!(!PostAppStopError::ActionFailed.is_retryable());
        assert!(!DeleteAppError::DeleteFailed.is_retryable());
        assert!(!PostAppsError::UploadFailed.is_retryable());
    }

    #[test]
    fn route_enums_classify_through_the_trait() {
        assert!(PatchDatabaseError::RateLimited.is_rate_limited());
        assert!(PostAppsError::UploadBusy.is_retryable());
        assert!(!PostAppsError::UploadBusy.is_rate_limited());
        assert!(!GetAppError::AppNotFound.is_retryable());
    }

    #[test]
    fn unknown_variant_is_classified_by_its_wire_string() {
        let code = GetAppEnvsError::Unknown("KEEP_CALM".into());
        assert!(code.is_rate_limited());
        assert!(code.is_retryable());
    }

    #[test]
    fn retired_rate_limit_codes_fall_back_to_unknown() {
        for code in ["RATE_LIMIT", "RATE_LIMIT_EXCEEDED"] {
            assert!(GetAppError::from_wire(code.to_owned()).is_unknown());
            assert!(
                GetAppNetworkLogsError::from_wire(code.to_owned())
                    .is_unknown()
            );
            assert!(PostObjectsError::from_wire(code.to_owned()).is_unknown());
        }
    }

    #[test]
    fn from_wire_parses_known_code_and_falls_back_to_unknown() {
        let got = PostAppSnapshotsError::from_wire(
            "DAILY_SNAPSHOTS_LIMIT_REACHED".to_owned(),
        );
        assert_eq!(got, PostAppSnapshotsError::DailySnapshotsLimitReached);
        let got =
            GetAppEnvsError::from_wire("APPLICATION_STOPPING".to_owned());
        assert_eq!(
            got,
            GetAppEnvsError::Unknown("APPLICATION_STOPPING".into())
        );
    }

    #[test]
    fn erase_returns_the_wire_string_known_or_not() {
        assert_eq!(
            GetObjectsInfoError::ObjectNotFound.erase(),
            ErrorCode::from("OBJECT_NOT_FOUND")
        );
        let code = GetObjectsInfoError::Unknown("APPLICATION_STOPPING".into());
        assert_eq!(code.erase(), ErrorCode::from("APPLICATION_STOPPING"));
    }

    #[test]
    fn route_code_roundtrips_through_serde() {
        let json = serde_json::to_string(&PostAppEnvsError::TooManyEnvVars)
            .expect("serializes");
        assert_eq!(json, r#""TOO_MANY_ENV_VARS""#);
        let back: PostAppEnvsError =
            serde_json::from_str(&json).expect("deserializes");
        assert_eq!(back, PostAppEnvsError::TooManyEnvVars);
    }

    #[test]
    fn route_enum_compares_with_error_code_symmetrically() {
        let erased = ErrorCode::from("TOO_MANY_ENV_VARS");
        assert!(PostAppEnvsError::TooManyEnvVars == erased);
        assert!(erased == PostAppEnvsError::TooManyEnvVars);
        assert!(erased != PostAppEnvsError::EnvBusy);
    }
}
