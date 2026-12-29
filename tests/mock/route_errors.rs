//! For every route, a code its enum lists decodes into that variant, and
//! a code another route documents decodes into `Unknown` with the wire
//! string kept.

use std::collections::HashMap;

use futures_util::StreamExt;
use jiff::Timestamp;
use serde_json::json;
use squarecloud::resources::RealtimeStream;
use squarecloud::{
    ApiError, CommitError,
    errors::{
        DeleteAppDeployGithubAppError, DeleteAppEnvsError, DeleteAppError,
        DeleteAppFileError, DeleteDatabaseError, DeleteObjectsChunkedError,
        DeleteObjectsError, DeleteSharesError,
        DeleteWorkspaceApplicationsError, DeleteWorkspaceDatabasesError,
        DeleteWorkspaceMembersError, DeleteWorkspacesError,
        DeleteWorkspacesLeaveError, GetAccountSettingsError,
        GetAccountStatsError, GetAppCurrentDeploymentError,
        GetAppDeploymentsError, GetAppEnvsError, GetAppError,
        GetAppFileContentError, GetAppFilesError, GetAppLogsError,
        GetAppMetricsError, GetAppNetworkAnalyticsError,
        GetAppNetworkDnsError, GetAppNetworkErrorsError,
        GetAppNetworkLogsError, GetAppNetworkOutboundError,
        GetAppNetworkPerformanceError, GetAppRealtimeError,
        GetAppSnapshotsError, GetAppSnapshotsRestoreError, GetAppStatusError,
        GetAppsDomainsError, GetAppsLoadBalancersError, GetAppsStatusError,
        GetDatabaseCertificateError, GetDatabaseError,
        GetDatabaseMetricsError, GetDatabaseSnapshotsError,
        GetDatabaseSnapshotsRestoreError, GetDatabaseStatusError,
        GetDatabasesStatusError, GetObjectsChunkedError,
        GetObjectsChunkedOpenError, GetObjectsDownloadError, GetObjectsError,
        GetObjectsInfoError, GetS3CredentialsError, GetServiceStatusError,
        GetSharesError, GetUsersMeError, GetUsersSnapshotsError,
        GetWorkspaceError, GetWorkspaceMembersCodeError, GetWorkspacesError,
        PatchAppFileError, PatchDatabaseError, PatchObjectsChunkedError,
        PatchObjectsError, PatchWorkspaceMembersError, PatchWorkspacesError,
        PostAppCommitError, PostAppDeployGithubAppError,
        PostAppDeployWebhookError, PostAppEnvsError,
        PostAppNetworkCustomError, PostAppNetworkPurgeCacheError,
        PostAppRestartError, PostAppSnapshotsError,
        PostAppSnapshotsRestoreError, PostAppStartError, PostAppStopError,
        PostAppsError, PostDatabaseSnapshotsError,
        PostDatabaseSnapshotsRestoreError, PostDatabaseStartError,
        PostDatabaseStopError, PostDatabasesError, PostObjectsChunkedError,
        PostObjectsCopyError, PostObjectsError, PostSharesError,
        PostUploadTokensError, PostWorkspaceApplicationsError,
        PostWorkspaceDatabasesError, PostWorkspaceMembersError,
        PostWorkspacesError, PutAccountSettingsError, PutAppEnvsError,
        PutAppFileError, PutObjectsChunkedError, RedefineCredentialError,
        ServiceErrorCode, UploadLargeError,
    },
    types::{
        BlobCopy, BlobDownloadOptions, BlobListOptions, BlobRetry, BlobRule,
        BlobShareOptions, BlobUpdate, BlobUploadOptions, BlobUploadToken,
        CredentialType, DatabaseType, MemberUpdate, WorkspaceUpdate,
    },
};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

/// Answers every request with the error envelope of `code`.
async fn answer_with(server: &MockServer, code: &str) {
    server.reset().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "status": "error",
            "code": code
        })))
        .mount(server)
        .await;
}

fn code_of<T: std::fmt::Debug, C: ServiceErrorCode>(
    result: Result<T, ApiError<C>>,
) -> C {
    match result {
        Err(ApiError::Service { code }) => code,
        other => panic!("expected a service error, got {other:?}"),
    }
}

fn commit_code<T: std::fmt::Debug>(
    result: Result<T, CommitError>,
) -> PostAppCommitError {
    match result {
        Err(CommitError::Api(ApiError::Service { code })) => code,
        other => panic!("expected a service error, got {other:?}"),
    }
}

async fn realtime_code(mut stream: RealtimeStream) -> GetAppRealtimeError {
    match stream.next().await {
        Some(Err(ApiError::Service { code })) => code,
        other => panic!("expected a service error, got {other:?}"),
    }
}

fn assert_unknown<C: ServiceErrorCode>(code: C, wire: &str) {
    assert!(code.is_unknown(), "{wire} decoded as {code:?}");
    assert_eq!(code.erase().as_str(), wire);
}

#[tokio::test]
async fn app_errors_decode_into_the_route_enum() {
    let (client, server) = crate::mock_client().await;
    let envs = HashMap::from([("KEY".to_owned(), "value".to_owned())]);
    // deploy_integration
    answer_with(&server, "APP_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").deploy_integration().await),
        GetAppCurrentDeploymentError::AppNotFound
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").deploy_integration().await),
        "BRANCH_NOT_FOUND",
    );
    // list_deploys
    answer_with(&server, "APP_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").list_deploys().await),
        GetAppDeploymentsError::AppNotFound
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").list_deploys().await),
        "BRANCH_NOT_FOUND",
    );
    // set_webhook_integration
    answer_with(&server, "INVALID_ACCESS_TOKEN").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .set_webhook_integration("token".to_owned())
                .await
        ),
        PostAppDeployWebhookError::InvalidAccessToken
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(
            client
                .app("app-123")
                .set_webhook_integration("token".to_owned())
                .await,
        ),
        "BRANCH_NOT_FOUND",
    );
    // remove_webhook_integration
    answer_with(&server, "INVALID_ACCESS_TOKEN").await;
    assert_eq!(
        code_of(client.app("app-123").remove_webhook_integration().await),
        PostAppDeployWebhookError::InvalidAccessToken
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").remove_webhook_integration().await),
        "BRANCH_NOT_FOUND",
    );
    // link_github_app
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .link_github_app("owner/repo", "main")
                .await
        ),
        PostAppDeployGithubAppError::BranchNotFound
    );
    answer_with(&server, "CANNOT_SET_SUBDOMAIN").await;
    assert_unknown(
        code_of(
            client
                .app("app-123")
                .link_github_app("owner/repo", "main")
                .await,
        ),
        "CANNOT_SET_SUBDOMAIN",
    );
    // unlink_github_app
    answer_with(&server, "GIT_NOT_CONFIGURED").await;
    assert_eq!(
        code_of(client.app("app-123").unlink_github_app().await),
        DeleteAppDeployGithubAppError::GitNotConfigured
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").unlink_github_app().await),
        "BRANCH_NOT_FOUND",
    );
    // list_envs
    answer_with(&server, "STATIC_APP_ENV_NOT_SUPPORTED").await;
    assert_eq!(
        code_of(client.app("app-123").list_envs().await),
        GetAppEnvsError::StaticAppEnvNotSupported
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").list_envs().await),
        "BRANCH_NOT_FOUND",
    );
    // upsert_envs
    answer_with(&server, "ENV_CONTENT_TOO_LONG").await;
    assert_eq!(
        code_of(client.app("app-123").upsert_envs(&envs).await),
        PostAppEnvsError::EnvContentTooLong
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").upsert_envs(&envs).await),
        "BRANCH_NOT_FOUND",
    );
    // overwrite_envs
    answer_with(&server, "ENV_CONTENT_TOO_LONG").await;
    assert_eq!(
        code_of(client.app("app-123").overwrite_envs(&envs).await),
        PutAppEnvsError::EnvContentTooLong
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").overwrite_envs(&envs).await),
        "BRANCH_NOT_FOUND",
    );
    // delete_envs
    answer_with(&server, "ENV_FILE_UNPARSEABLE").await;
    assert_eq!(
        code_of(client.app("app-123").delete_envs(&["KEY".to_owned()]).await),
        DeleteAppEnvsError::EnvFileUnparseable
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").delete_envs(&["KEY".to_owned()]).await),
        "BRANCH_NOT_FOUND",
    );
    // analytics
    answer_with(&server, "INVALID_FILTER").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .analytics(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkAnalyticsError::InvalidFilter
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(
            client
                .app("app-123")
                .analytics(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await,
        ),
        "BRANCH_NOT_FOUND",
    );
    // dns_records
    answer_with(&server, "NO_CUSTOM_DOMAIN").await;
    assert_eq!(
        code_of(client.app("app-123").dns_records().await),
        GetAppNetworkDnsError::NoCustomDomain
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").dns_records().await),
        "BRANCH_NOT_FOUND",
    );
    // set_custom_domain
    answer_with(&server, "DNS_FAILED").await;
    assert_eq!(
        code_of(client.app("app-123").set_custom_domain("example.com").await),
        PostAppNetworkCustomError::DnsFailed
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").set_custom_domain("example.com").await),
        "BRANCH_NOT_FOUND",
    );
    // attach_custom_domain
    answer_with(&server, "DNS_FAILED").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .attach_custom_domain("example.com")
                .await
        ),
        PostAppNetworkCustomError::DnsFailed
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(
            client
                .app("app-123")
                .attach_custom_domain("example.com")
                .await,
        ),
        "BRANCH_NOT_FOUND",
    );
    // network_errors
    answer_with(&server, "UNABLE_TO_FETCH_ERRORS").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_errors(false, Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkErrorsError::UnableToFetchErrors
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(
            client
                .app("app-123")
                .network_errors(false, Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await,
        ),
        "BRANCH_NOT_FOUND",
    );
    // network_logs
    answer_with(&server, "UNABLE_TO_FETCH_ANALYTICS").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_logs(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkLogsError::UnableToFetchAnalytics
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(
            client
                .app("app-123")
                .network_logs(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await,
        ),
        "BRANCH_NOT_FOUND",
    );
    // network_outbound
    answer_with(&server, "OUTBOUND_FAILED").await;
    assert_eq!(
        code_of(client.app("app-123").network_outbound().await),
        GetAppNetworkOutboundError::OutboundFailed
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").network_outbound().await),
        "BRANCH_NOT_FOUND",
    );
    // network_performance
    answer_with(&server, "UNABLE_TO_FETCH_PERFORMANCE").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_performance(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkPerformanceError::UnableToFetchPerformance
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(
            client
                .app("app-123")
                .network_performance(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await,
        ),
        "BRANCH_NOT_FOUND",
    );
    // purge_cache
    answer_with(&server, "NO_DOMAIN").await;
    assert_eq!(
        code_of(client.app("app-123").purge_cache().await),
        PostAppNetworkPurgeCacheError::NoDomain
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").purge_cache().await),
        "BRANCH_NOT_FOUND",
    );
    // start
    answer_with(&server, "CONTAINER_TEMPORARILY_SUSPENDED").await;
    assert_eq!(
        code_of(client.app("app-123").start().await),
        PostAppStartError::ContainerTemporarilySuspended
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").start().await),
        "BRANCH_NOT_FOUND",
    );
    // restart
    answer_with(&server, "CONTAINER_TEMPORARILY_SUSPENDED").await;
    assert_eq!(
        code_of(client.app("app-123").restart().await),
        PostAppRestartError::ContainerTemporarilySuspended
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").restart().await),
        "BRANCH_NOT_FOUND",
    );
    // stop
    answer_with(&server, "CONTAINER_TEMPORARILY_SUSPENDED").await;
    assert_eq!(
        code_of(client.app("app-123").stop().await),
        PostAppStopError::ContainerTemporarilySuspended
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").stop().await),
        "BRANCH_NOT_FOUND",
    );
    // status
    answer_with(&server, "WORKSPACE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").status().await),
        GetAppStatusError::WorkspaceNotFound
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").status().await),
        "BRANCH_NOT_FOUND",
    );
    // status_raw
    answer_with(&server, "WORKSPACE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").status_raw().await),
        GetAppStatusError::WorkspaceNotFound
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").status_raw().await),
        "BRANCH_NOT_FOUND",
    );
    // info
    answer_with(&server, "APP_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").info().await),
        GetAppError::AppNotFound
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").info().await),
        "BRANCH_NOT_FOUND",
    );
    // metrics
    answer_with(&server, "METRICS_NOT_SUPPORTED").await;
    assert_eq!(
        code_of(client.app("app-123").metrics().await),
        GetAppMetricsError::MetricsNotSupported
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").metrics().await),
        "BRANCH_NOT_FOUND",
    );
    // logs
    answer_with(&server, "APP_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").logs().await),
        GetAppLogsError::AppNotFound
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").logs().await),
        "BRANCH_NOT_FOUND",
    );
    // delete
    answer_with(&server, "DELETE_FAILED").await;
    assert_eq!(
        code_of(client.app("app-123").delete().await),
        DeleteAppError::DeleteFailed
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").delete().await),
        "BRANCH_NOT_FOUND",
    );
    // list_snapshots
    answer_with(&server, "SNAPSHOTS_UNAVAILABLE").await;
    assert_eq!(
        code_of(client.app("app-123").list_snapshots().await),
        GetAppSnapshotsError::SnapshotsUnavailable
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").list_snapshots().await),
        "BRANCH_NOT_FOUND",
    );
    // create_snapshot
    answer_with(&server, "SNAPSHOT_TOO_LARGE").await;
    assert_eq!(
        code_of(client.app("app-123").create_snapshot().await),
        PostAppSnapshotsError::SnapshotTooLarge
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").create_snapshot().await),
        "BRANCH_NOT_FOUND",
    );
    // restore_snapshot
    answer_with(&server, "DAILY_RESTORES_LIMIT_REACHED").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .restore_snapshot("s".to_owned(), "v".to_owned())
                .await
        ),
        PostAppSnapshotsRestoreError::DailyRestoresLimitReached
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(
            client
                .app("app-123")
                .restore_snapshot("s".to_owned(), "v".to_owned())
                .await,
        ),
        "BRANCH_NOT_FOUND",
    );
    // restore_status
    answer_with(&server, "APP_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").restore_status().await),
        GetAppSnapshotsRestoreError::AppNotFound
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").restore_status().await),
        "BRANCH_NOT_FOUND",
    );
    // file write
    answer_with(&server, "CANNOT_SET_SUBDOMAIN").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").write("x").await),
        PutAppFileError::CannotSetSubdomain
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").file("/a.txt").write("x").await),
        "BRANCH_NOT_FOUND",
    );
    // file read
    answer_with(&server, "INVALID_ENCODING").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").read("/a.txt").await),
        GetAppFileContentError::InvalidEncoding
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").file("/a.txt").read("/a.txt").await),
        "BRANCH_NOT_FOUND",
    );
    // file delete
    answer_with(&server, "INVALID_PATH").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").delete().await),
        DeleteAppFileError::InvalidPath
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").file("/a.txt").delete().await),
        "BRANCH_NOT_FOUND",
    );
    // file move_to
    answer_with(&server, "DESTINATION_EXISTS").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").move_to("/b.txt").await),
        PatchAppFileError::DestinationExists
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").file("/a.txt").move_to("/b.txt").await),
        "BRANCH_NOT_FOUND",
    );
    // all_files
    answer_with(&server, "FILE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").all_files("/").await),
        GetAppFilesError::FileNotFound
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        code_of(client.app("app-123").file("/a.txt").all_files("/").await),
        "BRANCH_NOT_FOUND",
    );
    // commit
    answer_with(&server, "COMMIT_FAILED").await;
    assert_eq!(
        commit_code(client.app("app-123").commit(vec![0; 16]).await),
        PostAppCommitError::CommitFailed
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        commit_code(client.app("app-123").commit(vec![0; 16]).await),
        "BRANCH_NOT_FOUND",
    );
    // realtime
    answer_with(&server, "REALTIME_MAX_CONNECTIONS").await;
    assert_eq!(
        realtime_code(client.app("app-123").realtime()).await,
        GetAppRealtimeError::RealtimeMaxConnections
    );
    answer_with(&server, "BRANCH_NOT_FOUND").await;
    assert_unknown(
        realtime_code(client.app("app-123").realtime()).await,
        "BRANCH_NOT_FOUND",
    );
}

#[tokio::test]
async fn database_errors_decode_into_the_route_enum() {
    let (client, server) = crate::mock_client().await;
    // certificate
    answer_with(&server, "DATABASE_NOT_RUNNING").await;
    assert_eq!(
        code_of(client.database("db-123").certificate().await),
        GetDatabaseCertificateError::DatabaseNotRunning
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").certificate().await),
        "NO_UPDATE_DATA",
    );
    // redefine_credential password
    answer_with(&server, "INVALID_RESET_TYPE").await;
    assert_eq!(
        code_of(
            client
                .database("db-123")
                .redefine_credential(CredentialType::Password)
                .await
        ),
        RedefineCredentialError::InvalidResetType
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(
            client
                .database("db-123")
                .redefine_credential(CredentialType::Password)
                .await,
        ),
        "NO_UPDATE_DATA",
    );
    // redefine_credential certificate
    answer_with(&server, "INVALID_RESET_TYPE").await;
    assert_eq!(
        code_of(
            client
                .database("db-123")
                .redefine_credential(CredentialType::Certificate)
                .await
        ),
        RedefineCredentialError::InvalidResetType
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(
            client
                .database("db-123")
                .redefine_credential(CredentialType::Certificate)
                .await,
        ),
        "NO_UPDATE_DATA",
    );
    // info
    answer_with(&server, "DATABASE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.database("db-123").info().await),
        GetDatabaseError::DatabaseNotFound
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").info().await),
        "NO_UPDATE_DATA",
    );
    // start
    answer_with(&server, "ACTION_FAILED").await;
    assert_eq!(
        code_of(client.database("db-123").start().await),
        PostDatabaseStartError::ActionFailed
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").start().await),
        "NO_UPDATE_DATA",
    );
    // stop
    answer_with(&server, "ACTION_FAILED").await;
    assert_eq!(
        code_of(client.database("db-123").stop().await),
        PostDatabaseStopError::ActionFailed
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").stop().await),
        "NO_UPDATE_DATA",
    );
    // status
    answer_with(&server, "WORKSPACE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.database("db-123").status().await),
        GetDatabaseStatusError::WorkspaceNotFound
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").status().await),
        "NO_UPDATE_DATA",
    );
    // status_raw
    answer_with(&server, "WORKSPACE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.database("db-123").status_raw().await),
        GetDatabaseStatusError::WorkspaceNotFound
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").status_raw().await),
        "NO_UPDATE_DATA",
    );
    // metrics
    answer_with(&server, "INVALID_PARAMETERS").await;
    assert_eq!(
        code_of(client.database("db-123").metrics().await),
        GetDatabaseMetricsError::InvalidParameters
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").metrics().await),
        "NO_UPDATE_DATA",
    );
    // edit
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_eq!(
        code_of(client.database("db-123").edit(Some("name"), None).await),
        PatchDatabaseError::NoUpdateData
    );
    answer_with(&server, "SNAPSHOT_DATABASE_MISMATCH").await;
    assert_unknown(
        code_of(client.database("db-123").edit(Some("name"), None).await),
        "SNAPSHOT_DATABASE_MISMATCH",
    );
    // delete
    answer_with(&server, "UPGRADE_IN_PROGRESS").await;
    assert_eq!(
        code_of(client.database("db-123").delete().await),
        DeleteDatabaseError::UpgradeInProgress
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").delete().await),
        "NO_UPDATE_DATA",
    );
    // list_snapshots
    answer_with(&server, "SNAPSHOTS_UNAVAILABLE").await;
    assert_eq!(
        code_of(client.database("db-123").list_snapshots().await),
        GetDatabaseSnapshotsError::SnapshotsUnavailable
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").list_snapshots().await),
        "NO_UPDATE_DATA",
    );
    // create_snapshot
    answer_with(&server, "DAILY_SNAPSHOTS_LIMIT_REACHED").await;
    assert_eq!(
        code_of(client.database("db-123").create_snapshot().await),
        PostDatabaseSnapshotsError::DailySnapshotsLimitReached
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").create_snapshot().await),
        "NO_UPDATE_DATA",
    );
    // restore_snapshot
    answer_with(&server, "SNAPSHOT_DATABASE_MISMATCH").await;
    assert_eq!(
        code_of(
            client
                .database("db-123")
                .restore_snapshot("s".to_owned(), "v".to_owned())
                .await
        ),
        PostDatabaseSnapshotsRestoreError::SnapshotDatabaseMismatch
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(
            client
                .database("db-123")
                .restore_snapshot("s".to_owned(), "v".to_owned())
                .await,
        ),
        "NO_UPDATE_DATA",
    );
    // restore_status
    answer_with(&server, "DATABASE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.database("db-123").restore_status().await),
        GetDatabaseSnapshotsRestoreError::DatabaseNotFound
    );
    answer_with(&server, "NO_UPDATE_DATA").await;
    assert_unknown(
        code_of(client.database("db-123").restore_status().await),
        "NO_UPDATE_DATA",
    );
}

#[tokio::test]
async fn workspace_errors_decode_into_the_route_enum() {
    let (client, server) = crate::mock_client().await;
    // add_app
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").add_app("app-1").await),
        PostWorkspaceApplicationsError::ApplicationsLimitReached
    );
    answer_with(&server, "CANNOT_EDIT_OWNER").await;
    assert_unknown(
        code_of(client.workspace("ws-123").add_app("app-1").await),
        "CANNOT_EDIT_OWNER",
    );
    // remove_app
    answer_with(&server, "INVALID_ID").await;
    assert_eq!(
        code_of(client.workspace("ws-123").remove_app("app-1").await),
        DeleteWorkspaceApplicationsError::InvalidId
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").remove_app("app-1").await),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // add_database
    answer_with(&server, "DATABASES_LIMIT_REACHED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").add_database("db-1").await),
        PostWorkspaceDatabasesError::DatabasesLimitReached
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").add_database("db-1").await),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // remove_database
    answer_with(&server, "INVALID_ID").await;
    assert_eq!(
        code_of(client.workspace("ws-123").remove_database("db-1").await),
        DeleteWorkspaceDatabasesError::InvalidId
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").remove_database("db-1").await),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // get_invite_code
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.workspace("ws-123").get_invite_code().await),
        GetWorkspaceMembersCodeError::KeepCalm
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").get_invite_code().await),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // invite_member
    answer_with(&server, "CANNOT_INVITE_OWNER").await;
    assert_eq!(
        code_of(
            client
                .workspace("ws-123")
                .invite_member("code", "member")
                .await
        ),
        PostWorkspaceMembersError::CannotInviteOwner
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(
            client
                .workspace("ws-123")
                .invite_member("code", "member")
                .await,
        ),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // update_member
    answer_with(&server, "CANNOT_EDIT_OWNER").await;
    assert_eq!(
        code_of(
            client
                .workspace("ws-123")
                .update_member("member-1", MemberUpdate::new().no_expiry())
                .await
        ),
        PatchWorkspaceMembersError::CannotEditOwner
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(
            client
                .workspace("ws-123")
                .update_member("member-1", MemberUpdate::new().no_expiry())
                .await,
        ),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // remove_member
    answer_with(&server, "MEMBER_NOT_FOUND").await;
    assert_eq!(
        code_of(client.workspace("ws-123").remove_member("member-1").await),
        DeleteWorkspaceMembersError::MemberNotFound
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").remove_member("member-1").await),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // info
    answer_with(&server, "WORKSPACE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.workspace("ws-123").info().await),
        GetWorkspaceError::WorkspaceNotFound
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").info().await),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // update
    answer_with(&server, "INVALID_ICON").await;
    assert_eq!(
        code_of(
            client
                .workspace("ws-123")
                .update(WorkspaceUpdate::new().name("Bots"))
                .await
        ),
        PatchWorkspacesError::InvalidIcon
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(
            client
                .workspace("ws-123")
                .update(WorkspaceUpdate::new().name("Bots"))
                .await,
        ),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // apps_status
    answer_with(&server, "WORKSPACE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.workspace("ws-123").apps_status().await),
        GetAppsStatusError::WorkspaceNotFound
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").apps_status().await),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // databases_status
    answer_with(&server, "WORKSPACE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.workspace("ws-123").databases_status().await),
        GetDatabasesStatusError::WorkspaceNotFound
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").databases_status().await),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // leave
    answer_with(&server, "CANNOT_LEAVE_OWNER").await;
    assert_eq!(
        code_of(client.workspace("ws-123").leave().await),
        DeleteWorkspacesLeaveError::CannotLeaveOwner
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").leave().await),
        "APPLICATIONS_LIMIT_REACHED",
    );
    // delete
    answer_with(&server, "INVALID_ID").await;
    assert_eq!(
        code_of(client.workspace("ws-123").delete().await),
        DeleteWorkspacesError::InvalidId
    );
    answer_with(&server, "APPLICATIONS_LIMIT_REACHED").await;
    assert_unknown(
        code_of(client.workspace("ws-123").delete().await),
        "APPLICATIONS_LIMIT_REACHED",
    );
}

#[tokio::test]
async fn blob_errors_decode_into_the_route_enum() {
    let (client, server) = crate::mock_client().await;
    // rules
    answer_with(&server, "ACCOUNT_BLOCKED").await;
    assert_eq!(
        code_of(client.blob().rules().await),
        GetAccountSettingsError::AccountBlocked
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(code_of(client.blob().rules().await), "API_KEY_REQUIRED");
    // set_rules
    answer_with(&server, "DUPLICATE_RULE_PREFIX").await;
    assert_eq!(
        code_of(client.blob().set_rules(&[BlobRule::new("tmp")]).await),
        PutAccountSettingsError::DuplicateRulePrefix
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().set_rules(&[BlobRule::new("tmp")]).await),
        "API_KEY_REQUIRED",
    );
    // create_upload_token
    answer_with(&server, "DUPLICATE_RULE_PREFIX").await;
    assert_eq!(
        code_of(
            client
                .blob()
                .create_upload_token(BlobUploadToken::new())
                .await
        ),
        PostUploadTokensError::DuplicateRulePrefix
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(
            client
                .blob()
                .create_upload_token(BlobUploadToken::new())
                .await,
        ),
        "API_KEY_REQUIRED",
    );
    // create_share
    answer_with(&server, "INVALID_DOWNLOAD_EXPIRES").await;
    assert_eq!(
        code_of(
            client
                .blob()
                .create_share("pub/1/a.png", BlobShareOptions::new())
                .await
        ),
        PostSharesError::InvalidDownloadExpires
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(
            client
                .blob()
                .create_share("pub/1/a.png", BlobShareOptions::new())
                .await,
        ),
        "API_KEY_REQUIRED",
    );
    // shares
    answer_with(&server, "INVALID_DOWNLOAD_EXPIRES").await;
    assert_eq!(
        code_of(client.blob().shares().await),
        GetSharesError::InvalidDownloadExpires
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(code_of(client.blob().shares().await), "API_KEY_REQUIRED");
    // revoke_share
    answer_with(&server, "INVALID_DOWNLOAD_EXPIRES").await;
    assert_eq!(
        code_of(client.blob().revoke_share("share-1").await),
        DeleteSharesError::InvalidDownloadExpires
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().revoke_share("share-1").await),
        "API_KEY_REQUIRED",
    );
    // s3_credentials
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_eq!(
        code_of(client.blob().s3_credentials().await),
        GetS3CredentialsError::ApiKeyRequired
    );
    answer_with(&server, "LIST_FAILED").await;
    assert_unknown(
        code_of(client.blob().s3_credentials().await),
        "LIST_FAILED",
    );
    // start_chunked
    answer_with(&server, "BLOCKED_FILE_TYPE").await;
    assert_eq!(
        code_of(
            client
                .blob()
                .start_chunked("a", "a.bin", BlobUploadOptions::new())
                .await
        ),
        PostObjectsChunkedError::BlockedFileType
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(
            client
                .blob()
                .start_chunked("a", "a.bin", BlobUploadOptions::new())
                .await,
        ),
        "API_KEY_REQUIRED",
    );
    // upload_part
    answer_with(&server, "STORAGE_QUOTA_EXCEEDED").await;
    assert_eq!(
        code_of(
            client
                .blob()
                .upload_part("token", 1, b"part".as_slice())
                .await
        ),
        PutObjectsChunkedError::StorageQuotaExceeded
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(
            client
                .blob()
                .upload_part("token", 1, b"part".as_slice())
                .await,
        ),
        "API_KEY_REQUIRED",
    );
    // chunked_status
    answer_with(&server, "CHUNK_TOO_LARGE").await;
    assert_eq!(
        code_of(client.blob().chunked_status("token").await),
        GetObjectsChunkedError::ChunkTooLarge
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().chunked_status("token").await),
        "API_KEY_REQUIRED",
    );
    // complete_chunked
    answer_with(&server, "BLOCKED_FILE_TYPE").await;
    assert_eq!(
        code_of(client.blob().complete_chunked("token").await),
        PatchObjectsChunkedError::BlockedFileType
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().complete_chunked("token").await),
        "API_KEY_REQUIRED",
    );
    // abort_chunked
    answer_with(&server, "CHUNK_TOO_LARGE").await;
    assert_eq!(
        code_of(client.blob().abort_chunked("token").await),
        DeleteObjectsChunkedError::ChunkTooLarge
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().abort_chunked("token").await),
        "API_KEY_REQUIRED",
    );
    // open_uploads
    answer_with(&server, "CHUNK_TOO_LARGE").await;
    assert_eq!(
        code_of(client.blob().open_uploads().await),
        GetObjectsChunkedOpenError::ChunkTooLarge
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().open_uploads().await),
        "API_KEY_REQUIRED",
    );
    // upload_large
    answer_with(&server, "BLOCKED_FILE_TYPE").await;
    assert_eq!(
        code_of(
            client
                .blob()
                .upload_large(
                    "a",
                    "a.bin",
                    &[0; 1024],
                    BlobUploadOptions::new(),
                    BlobRetry::new().retries(0)
                )
                .await
        ),
        UploadLargeError::BlockedFileType
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(
            client
                .blob()
                .upload_large(
                    "a",
                    "a.bin",
                    &[0; 1024],
                    BlobUploadOptions::new(),
                    BlobRetry::new().retries(0),
                )
                .await,
        ),
        "API_KEY_REQUIRED",
    );
    // upload_with
    answer_with(&server, "BLOCKED_FILE_TYPE").await;
    assert_eq!(
        code_of(
            client
                .blob()
                .upload_with(
                    "a",
                    "a.bin",
                    b"data".as_slice(),
                    BlobUploadOptions::new()
                )
                .await
        ),
        PostObjectsError::BlockedFileType
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(
            client
                .blob()
                .upload_with(
                    "a",
                    "a.bin",
                    b"data".as_slice(),
                    BlobUploadOptions::new(),
                )
                .await,
        ),
        "API_KEY_REQUIRED",
    );
    // list
    answer_with(&server, "LIST_FAILED").await;
    assert_eq!(
        code_of(client.blob().list(None, None).await),
        GetObjectsError::ListFailed
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().list(None, None).await),
        "API_KEY_REQUIRED",
    );
    // list_with
    answer_with(&server, "LIST_FAILED").await;
    assert_eq!(
        code_of(client.blob().list_with(BlobListOptions::new()).await),
        GetObjectsError::ListFailed
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().list_with(BlobListOptions::new()).await),
        "API_KEY_REQUIRED",
    );
    // delete
    answer_with(&server, "CHECKSUM_MISMATCH").await;
    assert_eq!(
        code_of(client.blob().delete("pub/1/a.png").await),
        DeleteObjectsError::ChecksumMismatch
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().delete("pub/1/a.png").await),
        "API_KEY_REQUIRED",
    );
    // delete_many
    answer_with(&server, "CHECKSUM_MISMATCH").await;
    assert_eq!(
        code_of(
            client
                .blob()
                .delete_many(&["pub/1/a.png", "pub/1/b.png"])
                .await
        ),
        DeleteObjectsError::ChecksumMismatch
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(
            client
                .blob()
                .delete_many(&["pub/1/a.png", "pub/1/b.png"])
                .await,
        ),
        "API_KEY_REQUIRED",
    );
    // info
    answer_with(&server, "CHECKSUM_MISMATCH").await;
    assert_eq!(
        code_of(client.blob().info("pub/1/a.png").await),
        GetObjectsInfoError::ChecksumMismatch
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().info("pub/1/a.png").await),
        "API_KEY_REQUIRED",
    );
    // update
    answer_with(&server, "PRIVATE_STORAGE_UNAVAILABLE").await;
    assert_eq!(
        code_of(
            client
                .blob()
                .update(&["pub/1/a.png"], BlobUpdate::new().private(true))
                .await
        ),
        PatchObjectsError::PrivateStorageUnavailable
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(
            client
                .blob()
                .update(&["pub/1/a.png"], BlobUpdate::new().private(true))
                .await,
        ),
        "API_KEY_REQUIRED",
    );
    // copy
    answer_with(&server, "FILE_TYPE_NOT_ALLOWED").await;
    assert_eq!(
        code_of(client.blob().copy("pub/1/a.png", BlobCopy::to("b")).await),
        PostObjectsCopyError::FileTypeNotAllowed
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(client.blob().copy("pub/1/a.png", BlobCopy::to("b")).await),
        "API_KEY_REQUIRED",
    );
    // download_url
    answer_with(&server, "INVALID_DOWNLOAD_EXPIRES").await;
    assert_eq!(
        code_of(
            client
                .blob()
                .download_url("prv/1/a.png", BlobDownloadOptions::new())
                .await
        ),
        GetObjectsDownloadError::InvalidDownloadExpires
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(
        code_of(
            client
                .blob()
                .download_url("prv/1/a.png", BlobDownloadOptions::new())
                .await,
        ),
        "API_KEY_REQUIRED",
    );
    // stats
    answer_with(&server, "ACCOUNT_BLOCKED").await;
    assert_eq!(
        code_of(client.blob().stats().await),
        GetAccountStatsError::AccountBlocked
    );
    answer_with(&server, "API_KEY_REQUIRED").await;
    assert_unknown(code_of(client.blob().stats().await), "API_KEY_REQUIRED");
}

#[tokio::test]
async fn client_errors_decode_into_the_route_enum() {
    let (client, server) = crate::mock_client().await;
    // service_status
    answer_with(&server, "DATABASE_UNAVAILABLE").await;
    assert_eq!(
        code_of(client.service_status().await),
        GetServiceStatusError::DatabaseUnavailable
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(
        code_of(client.service_status().await),
        "DATABASE_CREATION_FAILED",
    );
    // me
    answer_with(&server, "INVALID_ACCESS_TOKEN").await;
    assert_eq!(
        code_of(client.me().await),
        GetUsersMeError::InvalidAccessToken
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(code_of(client.me().await), "DATABASE_CREATION_FAILED");
    // upload_app
    answer_with(&server, "EMPTY_RESPONSE").await;
    assert_eq!(
        code_of(client.upload_app(vec![0; 16]).await),
        PostAppsError::EmptyResponse
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(
        code_of(client.upload_app(vec![0; 16]).await),
        "DATABASE_CREATION_FAILED",
    );
    // all_domains
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.all_domains().await),
        GetAppsDomainsError::KeepCalm
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(
        code_of(client.all_domains().await),
        "DATABASE_CREATION_FAILED",
    );
    // load_balancers
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.load_balancers().await),
        GetAppsLoadBalancersError::KeepCalm
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(
        code_of(client.load_balancers().await),
        "DATABASE_CREATION_FAILED",
    );
    // all_apps_status
    answer_with(&server, "WORKSPACE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.all_apps_status().await),
        GetAppsStatusError::WorkspaceNotFound
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(
        code_of(client.all_apps_status().await),
        "DATABASE_CREATION_FAILED",
    );
    // create_database
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_eq!(
        code_of(
            client
                .create_database(
                    "db".to_owned(),
                    512,
                    DatabaseType::Postgres,
                    "17".to_owned()
                )
                .await
        ),
        PostDatabasesError::DatabaseCreationFailed
    );
    answer_with(&server, "EMPTY_RESPONSE").await;
    assert_unknown(
        code_of(
            client
                .create_database(
                    "db".to_owned(),
                    512,
                    DatabaseType::Postgres,
                    "17".to_owned(),
                )
                .await,
        ),
        "EMPTY_RESPONSE",
    );
    // all_database_status
    answer_with(&server, "WORKSPACE_NOT_FOUND").await;
    assert_eq!(
        code_of(client.all_database_status().await),
        GetDatabasesStatusError::WorkspaceNotFound
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(
        code_of(client.all_database_status().await),
        "DATABASE_CREATION_FAILED",
    );
    // create_workspace
    answer_with(&server, "WORKSPACE_CREATION_FAILED").await;
    assert_eq!(
        code_of(client.create_workspace("ws".to_owned()).await),
        PostWorkspacesError::WorkspaceCreationFailed
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(
        code_of(client.create_workspace("ws".to_owned()).await),
        "DATABASE_CREATION_FAILED",
    );
    // all_snapshots
    answer_with(&server, "INVALID_SCOPE").await;
    assert_eq!(
        code_of(client.all_snapshots(None).await),
        GetUsersSnapshotsError::InvalidScope
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(
        code_of(client.all_snapshots(None).await),
        "DATABASE_CREATION_FAILED",
    );
    // all_workspaces
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.all_workspaces().await),
        GetWorkspacesError::KeepCalm
    );
    answer_with(&server, "DATABASE_CREATION_FAILED").await;
    assert_unknown(
        code_of(client.all_workspaces().await),
        "DATABASE_CREATION_FAILED",
    );
}

/// Codes the spec does not document for the route, kept from earlier
/// versions, still decode into their variant.
#[tokio::test]
async fn kept_codes_decode_into_the_route_enum() {
    let (client, server) = crate::mock_client().await;
    let envs = HashMap::from([("KEY".to_owned(), "value".to_owned())]);
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(client.upload_app(vec![0; 16]).await),
        PostAppsError::PermissionDenied
    );
    answer_with(&server, "STORAGE_UPLOAD_FAILED").await;
    assert_eq!(
        code_of(client.upload_app(vec![0; 16]).await),
        PostAppsError::StorageUploadFailed
    );
    answer_with(&server, "UPLOAD_BUSY").await;
    assert_eq!(
        code_of(client.upload_app(vec![0; 16]).await),
        PostAppsError::UploadBusy
    );
    answer_with(&server, "UPLOAD_BUSY").await;
    assert_eq!(
        commit_code(client.app("app-123").commit(vec![0; 16]).await),
        PostAppCommitError::UploadBusy
    );
    answer_with(&server, "STORAGE_UPLOAD_FAILED").await;
    assert_eq!(
        commit_code(client.app("app-123").commit(vec![0; 16]).await),
        PostAppCommitError::StorageUploadFailed
    );
    answer_with(&server, "READ_FAILED").await;
    assert_eq!(
        code_of(client.app("app-123").upsert_envs(&envs).await),
        PostAppEnvsError::ReadFailed
    );
    answer_with(&server, "WRITE_FAILED").await;
    assert_eq!(
        code_of(client.app("app-123").upsert_envs(&envs).await),
        PostAppEnvsError::WriteFailed
    );
    answer_with(&server, "READ_FAILED").await;
    assert_eq!(
        code_of(client.app("app-123").overwrite_envs(&envs).await),
        PutAppEnvsError::ReadFailed
    );
    answer_with(&server, "WRITE_FAILED").await;
    assert_eq!(
        code_of(client.app("app-123").overwrite_envs(&envs).await),
        PutAppEnvsError::WriteFailed
    );
    answer_with(&server, "READ_FAILED").await;
    assert_eq!(
        code_of(client.app("app-123").delete_envs(&["KEY".to_owned()]).await),
        DeleteAppEnvsError::ReadFailed
    );
    answer_with(&server, "WRITE_FAILED").await;
    assert_eq!(
        code_of(client.app("app-123").delete_envs(&["KEY".to_owned()]).await),
        DeleteAppEnvsError::WriteFailed
    );
    answer_with(&server, "INSUFFICIENT_MEMORY").await;
    assert_eq!(
        code_of(client.database("db-123").edit(Some("name"), None).await),
        PatchDatabaseError::InsufficientMemory
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(client.database("db-123").edit(Some("name"), None).await),
        PatchDatabaseError::PermissionDenied
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.database("db-123").edit(Some("name"), None).await),
        PatchDatabaseError::TwoFactorRequired
    );
    answer_with(&server, "INVALID_ACCESS_TOKEN").await;
    assert_eq!(
        code_of(client.me().await),
        GetUsersMeError::InvalidAccessToken
    );
    answer_with(&server, "USER_NOT_FOUND").await;
    assert_eq!(code_of(client.me().await), GetUsersMeError::UserNotFound);
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.all_snapshots(None).await),
        GetUsersSnapshotsError::KeepCalm
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(client.all_snapshots(None).await),
        GetUsersSnapshotsError::PermissionDenied
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.all_snapshots(None).await),
        GetUsersSnapshotsError::TwoFactorRequired
    );
    answer_with(&server, "USER_NOT_FOUND").await;
    assert_eq!(
        code_of(client.all_snapshots(None).await),
        GetUsersSnapshotsError::UserNotFound
    );
    answer_with(&server, "METRICS_NOT_SUPPORTED").await;
    assert_eq!(
        code_of(client.app("app-123").metrics().await),
        GetAppMetricsError::MetricsNotSupported
    );
    answer_with(&server, "CANNOT_SET_SUBDOMAIN").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").write("x").await),
        PutAppFileError::CannotSetSubdomain
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").write("x").await),
        PutAppFileError::InternalServerError
    );
    answer_with(&server, "RATE_LIMITED").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").write("x").await),
        PutAppFileError::RateLimited
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.app("app-123").list_deploys().await),
        GetAppDeploymentsError::KeepCalm
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.app("app-123").deploy_integration().await),
        GetAppCurrentDeploymentError::KeepCalm
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .link_github_app("owner/repo", "main")
                .await
        ),
        PostAppDeployGithubAppError::InternalServerError
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .link_github_app("owner/repo", "main")
                .await
        ),
        PostAppDeployGithubAppError::PermissionDenied
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .link_github_app("owner/repo", "main")
                .await
        ),
        PostAppDeployGithubAppError::TwoFactorRequired
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(client.app("app-123").unlink_github_app().await),
        DeleteAppDeployGithubAppError::PermissionDenied
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.app("app-123").unlink_github_app().await),
        DeleteAppDeployGithubAppError::TwoFactorRequired
    );
    answer_with(&server, "APP_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").read("/a.txt").await),
        GetAppFileContentError::AppNotFound
    );
    answer_with(&server, "APP_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").all_files("/").await),
        GetAppFilesError::AppNotFound
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").all_files("/").await),
        GetAppFilesError::KeepCalm
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").move_to("/b.txt").await),
        PatchAppFileError::KeepCalm
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.app("app-123").file("/a.txt").delete().await),
        DeleteAppFileError::KeepCalm
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(client.all_domains().await),
        GetAppsDomainsError::PermissionDenied
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.all_domains().await),
        GetAppsDomainsError::TwoFactorRequired
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(client.load_balancers().await),
        GetAppsLoadBalancersError::PermissionDenied
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.load_balancers().await),
        GetAppsLoadBalancersError::TwoFactorRequired
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.app("app-123").info().await),
        GetAppError::KeepCalm
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(client.app("app-123").delete().await),
        DeleteAppError::PermissionDenied
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.app("app-123").delete().await),
        DeleteAppError::TwoFactorRequired
    );
    answer_with(&server, "APP_NOT_FOUND").await;
    assert_eq!(
        code_of(client.app("app-123").logs().await),
        GetAppLogsError::AppNotFound
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        realtime_code(client.app("app-123").realtime()).await,
        GetAppRealtimeError::KeepCalm
    );
    answer_with(&server, "RATE_LIMITED").await;
    assert_eq!(
        realtime_code(client.app("app-123").realtime()).await,
        GetAppRealtimeError::RateLimited
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .analytics(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkAnalyticsError::InternalServerError
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .analytics(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkAnalyticsError::KeepCalm
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(client.app("app-123").purge_cache().await),
        PostAppNetworkPurgeCacheError::InternalServerError
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(client.app("app-123").network_outbound().await),
        GetAppNetworkOutboundError::InternalServerError
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_logs(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkLogsError::InternalServerError
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_logs(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkLogsError::KeepCalm
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_logs(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkLogsError::PermissionDenied
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_errors(false, Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkErrorsError::InternalServerError
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_errors(false, Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkErrorsError::KeepCalm
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_performance(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkPerformanceError::InternalServerError
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_performance(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkPerformanceError::KeepCalm
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .network_performance(Timestamp::UNIX_EPOCH, Timestamp::MAX)
                .await
        ),
        GetAppNetworkPerformanceError::PermissionDenied
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.app("app-123").list_snapshots().await),
        GetAppSnapshotsError::KeepCalm
    );
    answer_with(&server, "RATE_LIMITED").await;
    assert_eq!(
        code_of(client.app("app-123").create_snapshot().await),
        PostAppSnapshotsError::RateLimited
    );
    answer_with(&server, "RATE_LIMITED").await;
    assert_eq!(
        code_of(
            client
                .app("app-123")
                .restore_snapshot("s".to_owned(), "v".to_owned())
                .await
        ),
        PostAppSnapshotsRestoreError::RateLimited
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.database("db-123").certificate().await),
        GetDatabaseCertificateError::KeepCalm
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(
            client
                .database("db-123")
                .redefine_credential(CredentialType::Password)
                .await
        ),
        RedefineCredentialError::InternalServerError
    );
    answer_with(&server, "INTERNAL_SERVER_ERROR").await;
    assert_eq!(
        code_of(
            client
                .create_database(
                    "db".to_owned(),
                    512,
                    DatabaseType::Postgres,
                    "17".to_owned()
                )
                .await
        ),
        PostDatabasesError::InternalServerError
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(
            client
                .create_database(
                    "db".to_owned(),
                    512,
                    DatabaseType::Postgres,
                    "17".to_owned()
                )
                .await
        ),
        PostDatabasesError::PermissionDenied
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(
            client
                .create_database(
                    "db".to_owned(),
                    512,
                    DatabaseType::Postgres,
                    "17".to_owned()
                )
                .await
        ),
        PostDatabasesError::TwoFactorRequired
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.database("db-123").info().await),
        GetDatabaseError::KeepCalm
    );
    answer_with(&server, "PERMISSION_DENIED").await;
    assert_eq!(
        code_of(client.database("db-123").delete().await),
        DeleteDatabaseError::PermissionDenied
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.database("db-123").delete().await),
        DeleteDatabaseError::TwoFactorRequired
    );
    answer_with(&server, "KEEP_CALM").await;
    assert_eq!(
        code_of(client.database("db-123").list_snapshots().await),
        GetDatabaseSnapshotsError::KeepCalm
    );
    answer_with(&server, "RATE_LIMITED").await;
    assert_eq!(
        code_of(client.database("db-123").create_snapshot().await),
        PostDatabaseSnapshotsError::RateLimited
    );
    answer_with(&server, "RATE_LIMITED").await;
    assert_eq!(
        code_of(
            client
                .database("db-123")
                .restore_snapshot("s".to_owned(), "v".to_owned())
                .await
        ),
        PostDatabaseSnapshotsRestoreError::RateLimited
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").add_app("app-1").await),
        PostWorkspaceApplicationsError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").remove_app("app-1").await),
        DeleteWorkspaceApplicationsError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").add_database("db-1").await),
        PostWorkspaceDatabasesError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").remove_database("db-1").await),
        DeleteWorkspaceDatabasesError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").get_invite_code().await),
        GetWorkspaceMembersCodeError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(
            client
                .workspace("ws-123")
                .invite_member("code", "member")
                .await
        ),
        PostWorkspaceMembersError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").remove_member("member-1").await),
        DeleteWorkspaceMembersError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.all_workspaces().await),
        GetWorkspacesError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.create_workspace("ws".to_owned()).await),
        PostWorkspacesError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").delete().await),
        DeleteWorkspacesError::TwoFactorRequired
    );
    answer_with(&server, "TWO_FACTOR_REQUIRED").await;
    assert_eq!(
        code_of(client.workspace("ws-123").leave().await),
        DeleteWorkspacesLeaveError::TwoFactorRequired
    );
}
