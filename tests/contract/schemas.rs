use squarecloud::types::{
    AccountInfo, Analytics, AnalyticsItem, AppDomain, AppInfo, AppMetrics,
    AppSummary, Database, DatabaseInfo, DatabaseMetrics, DatabaseSummary,
    Deploy, DnsRecord, DomainVerification, FileContent, FileInfo,
    LoadBalancer, LoadBalancerApp, LoadBalancers, NetworkErrorByStatus,
    NetworkErrorPath, NetworkErrorTimeseries, NetworkErrors, NetworkLogEntry,
    NetworkPerformance, NetworkPerformanceColo, NetworkPerformanceCountry,
    NetworkPerformancePath, NetworkPerformanceTimeseries, NewWorkspace, Plan,
    RestoreStatus, RuntimeStats, RuntimeStatsListItem, ServiceStatus,
    Snapshot, SnapshotReference, UploadedApp, UserInfo, WorkspaceApp,
    WorkspaceInfo, WorkspaceMember,
};

use crate::validation::generate_json_variants_from_schema;

fn check_schema<T: serde::de::DeserializeOwned>(
    schema_name: &str,
    spec: &serde_json::Value,
) -> Vec<String> {
    let schemas = &spec["components"]["schemas"];
    check_schema_value::<T>(&schemas[schema_name], schemas)
}

/// Like [`check_schema`], for a schema that is not a named component.
fn check_schema_value<T: serde::de::DeserializeOwned>(
    schema: &serde_json::Value,
    schemas: &serde_json::Value,
) -> Vec<String> {
    generate_json_variants_from_schema(schema, schemas)
        .iter()
        .filter_map(|v| {
            serde_json::from_value::<T>(v.clone())
                .err()
                .map(|e| format!("{e}\n    json: {v}"))
        })
        .collect()
}

macro_rules! assert_schema {
    ($spec:expr, $schema:literal, $type:ty) => {
        let failures = check_schema::<$type>($schema, $spec);
        if !failures.is_empty() {
            panic!(
                "{} failure(s) deserializing {} as {}:\n  {}",
                failures.len(),
                $schema,
                stringify!($type),
                failures.join("\n  ")
            );
        }
    };
}

#[tokio::test]
async fn app_schema_deserializes_as_app_info() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "App", AppInfo);
}

#[tokio::test]
async fn snapshot_schema_deserializes_as_snapshot() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "Snapshot", Snapshot);
}

#[tokio::test]
async fn dns_record_schema_deserializes_as_dns_record() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "DNSRecord", DnsRecord);
}

#[tokio::test]
async fn plan_schema_deserializes_as_plan() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "Plan", Plan);
}

#[tokio::test]
async fn user_schema_deserializes_as_user_info() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "User", UserInfo);
}

#[tokio::test]
async fn file_entry_schema_deserializes_as_file_info() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "FileEntry", FileInfo);
}

#[tokio::test]
async fn deploy_event_schema_deserializes_as_deploy() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "DeployEvent", Deploy);
}

#[tokio::test]
async fn database_created_schema_deserializes_as_database() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "DatabaseCreated", Database);
}

#[tokio::test]
async fn database_schema_deserializes_as_database_info() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "Database", DatabaseInfo);
}

#[tokio::test]
async fn app_summary_schema_deserializes_as_app_summary() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "AppSummary", AppSummary);
}

#[tokio::test]
async fn workspace_member_schema_deserializes_as_workspace_member() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "WorkspaceMember", WorkspaceMember);
}

#[tokio::test]
async fn workspace_app_schema_deserializes_as_workspace_app() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "WorkspaceApp", WorkspaceApp);
}

#[tokio::test]
async fn workspace_schema_deserializes_as_workspace_info() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "Workspace", WorkspaceInfo);
}

#[tokio::test]
async fn database_summary_schema_deserializes_as_database_summary() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "DatabaseSummary", DatabaseSummary);
}

#[tokio::test]
async fn network_analytics_schema_deserializes_as_analytics() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "NetworkAnalytics", Analytics);
}

#[tokio::test]
async fn network_errors_schema_deserializes_as_network_errors() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "NetworkErrors", NetworkErrors);
}

#[tokio::test]
async fn network_analytics_buckets_deserialize_as_analytics_item() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "NetworkAnalyticsBucket", AnalyticsItem);
    assert_schema!(&spec, "NetworkAnalyticsTimeBucket", AnalyticsItem);
    assert_schema!(&spec, "NetworkAnalyticsTotalBucket", AnalyticsItem);
}

#[tokio::test]
async fn network_errors_items_deserialize() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "NetworkErrorsTopPath", NetworkErrorPath);
    assert_schema!(&spec, "NetworkErrorsTimeBucket", NetworkErrorTimeseries);
    let schemas = &spec["components"]["schemas"];
    let by_status =
        &schemas["NetworkErrors"]["properties"]["by_status"]["items"];
    let failures =
        check_schema_value::<NetworkErrorByStatus>(by_status, schemas);
    assert!(
        failures.is_empty(),
        "{} failure(s) deserializing NetworkErrors.by_status items:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

#[tokio::test]
async fn runtime_stats_schema_deserializes_as_runtime_stats() {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "RuntimeStats", RuntimeStats);
}

#[tokio::test]
async fn runtime_stats_list_item_schema_deserializes_as_runtime_stats_list_item()
 {
    let spec = crate::fetch_full_spec().await;
    assert_schema!(&spec, "RuntimeStatsListItem", RuntimeStatsListItem);
}

/// Checks the inline `response` schema of a route's success reply, or the
/// part of it at `pointer` (e.g. `/items` for the elements of a list).
///
/// Generated arrays hold one item with every field set, so the null and
/// absent variants of list items are checked here, one level at a time:
/// expanding them inside the parent multiplies the variants past what fits
/// in memory.
fn assert_route<T: serde::de::DeserializeOwned>(
    spec: &serde_json::Value,
    method: &str,
    path: &str,
    pointer: &str,
) {
    let responses = &spec["paths"][path][method]["responses"];
    let reply = if responses["200"].is_null() {
        &responses["201"]
    } else {
        &responses["200"]
    };
    let schema = reply["content"]["application/json"]["schema"]["properties"]
        ["response"]
        .pointer(pointer)
        .unwrap_or_else(|| panic!("no {pointer} in {method} {path} response"));
    let failures =
        check_schema_value::<T>(schema, &spec["components"]["schemas"]);
    assert!(
        failures.is_empty(),
        "{} failure(s) deserializing {method} {path} response{pointer} as {}:\n  {}",
        failures.len(),
        std::any::type_name::<T>(),
        failures.join("\n  ")
    );
}

#[tokio::test]
async fn service_status_response_deserializes_as_service_status() {
    let spec = crate::fetch_full_spec().await;
    let schema = &spec["paths"]["/v2/service/status"]["get"]["responses"]["200"]
        ["content"]["application/json"]["schema"];
    let failures = check_schema_value::<ServiceStatus>(
        schema,
        &spec["components"]["schemas"],
    );
    assert!(
        failures.is_empty(),
        "{} failure(s) deserializing GET /v2/service/status as ServiceStatus:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

#[tokio::test]
async fn me_response_deserializes_as_account_info() {
    let spec = crate::fetch_full_spec().await;
    assert_route::<AccountInfo>(&spec, "get", "/v2/users/me", "");
}

#[tokio::test]
async fn upload_response_deserializes_as_uploaded_app() {
    let spec = crate::fetch_full_spec().await;
    assert_route::<UploadedApp>(&spec, "post", "/v2/apps", "");
}

#[tokio::test]
async fn domains_response_deserializes_as_app_domain() {
    let spec = crate::fetch_full_spec().await;
    assert_route::<AppDomain>(&spec, "get", "/v2/apps/domains", "/items");
}

#[tokio::test]
async fn load_balancers_response_deserializes_as_load_balancers() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/load-balancers";
    assert_route::<LoadBalancers>(&spec, "get", path, "");
    assert_route::<LoadBalancer>(
        &spec,
        "get",
        path,
        "/properties/balancers/items",
    );
    assert_route::<LoadBalancerApp>(
        &spec,
        "get",
        path,
        "/properties/balancers/items/properties/apps/items",
    );
}

#[tokio::test]
async fn app_snapshot_created_response_deserializes_as_snapshot_reference() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/snapshots";
    assert_route::<SnapshotReference>(&spec, "post", path, "");
}

#[tokio::test]
async fn database_snapshot_created_response_deserializes_as_snapshot_reference()
 {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/databases/{databaseId}/snapshots";
    assert_route::<SnapshotReference>(&spec, "post", path, "");
}

#[tokio::test]
async fn current_deploy_response_deserializes_as_deploy() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/deployments/current";
    assert_route::<Deploy>(&spec, "get", path, "");
}

#[tokio::test]
async fn deploys_response_deserializes_as_deploy_list() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/deployments";
    // One list of events per deployment, which `list_deploys` flattens.
    assert_route::<Vec<Vec<Deploy>>>(&spec, "get", path, "");
    assert_route::<Deploy>(&spec, "get", path, "/items/items");
}

#[tokio::test]
async fn file_content_response_deserializes_as_file_content() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/files/content";
    assert_route::<FileContent>(&spec, "get", path, "");
}

#[tokio::test]
async fn network_analytics_response_deserializes_as_analytics() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/network/analytics";
    assert_route::<Analytics>(&spec, "get", path, "");
}

#[tokio::test]
async fn network_errors_response_deserializes_as_network_errors() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/network/errors";
    assert_route::<NetworkErrors>(&spec, "get", path, "");
}

#[tokio::test]
async fn network_logs_response_deserializes_as_network_log_entry() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/network/logs";
    assert_route::<NetworkLogEntry>(&spec, "get", path, "/items");
}

#[tokio::test]
async fn network_performance_response_deserializes_as_network_performance() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/network/performance";
    assert_route::<NetworkPerformance>(&spec, "get", path, "");
    assert_route::<NetworkPerformanceTimeseries>(
        &spec,
        "get",
        path,
        "/properties/timeseries/items",
    );
    assert_route::<NetworkPerformanceCountry>(
        &spec,
        "get",
        path,
        "/properties/countries/items",
    );
    assert_route::<NetworkPerformanceColo>(
        &spec,
        "get",
        path,
        "/properties/colos/items",
    );
    assert_route::<NetworkPerformancePath>(
        &spec,
        "get",
        path,
        "/properties/slowest_paths/items",
    );
}

#[tokio::test]
async fn app_metrics_response_deserializes_as_app_metrics() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/metrics";
    assert_route::<AppMetrics>(&spec, "get", path, "/items");
}

#[tokio::test]
async fn database_metrics_response_deserializes_as_database_metrics() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/databases/{databaseId}/metrics";
    assert_route::<DatabaseMetrics>(&spec, "get", path, "/items");
}

#[tokio::test]
async fn envs_response_deserializes_as_map() {
    let spec = crate::fetch_full_spec().await;
    let path = "/v2/apps/{appId}/envs";
    for method in ["get", "post", "put", "delete"] {
        assert_route::<std::collections::HashMap<String, String>>(
            &spec, method, path, "",
        );
    }
}

/// The restore state has no component of its own: it is the `response`
/// field of the `SnapshotRestoreStateResult` envelope.
#[tokio::test]
async fn snapshot_restore_state_deserializes_as_restore_status() {
    let spec = crate::fetch_full_spec().await;
    let schemas = &spec["components"]["schemas"];
    let state =
        &schemas["SnapshotRestoreStateResult"]["properties"]["response"];
    let failures = check_schema_value::<RestoreStatus>(state, schemas);
    assert!(
        failures.is_empty(),
        "{} failure(s) deserializing the restore state as RestoreStatus:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// The creation reply has no component of its own, and its schema leaves
/// `id` and `name` optional although the API always sends both, so this
/// checks the spec's example instead of generated variants.
#[tokio::test]
async fn workspace_created_example_deserializes_as_new_workspace() {
    let spec = crate::fetch_full_spec().await;
    let example = &spec["paths"]["/v2/workspaces"]["post"]["responses"]["200"]
        ["content"]["application/json"]["example"]["response"];
    let created: NewWorkspace = serde_json::from_value(example.clone())
        .unwrap_or_else(|e| panic!("{e}\n    json: {example}"));
    assert!(!created.id.is_empty());
    assert!(created.name.is_some_and(|name| !name.is_empty()));
}

/// `attach_custom_domain` reads `record` from the 403 the API answers for a
/// domain new to the account. `ErrorBody` does not describe it, so the
/// documented example is the contract.
#[tokio::test]
async fn domain_not_verified_example_record_deserializes_as_domain_verification()
 {
    let spec = crate::fetch_full_spec().await;
    let example = spec.pointer(
        "/paths/~1v2~1apps~1{appId}~1network~1custom/post/responses/403\
         /content/application~1json/examples/domain_not_verified/value",
    );
    let example =
        example.expect("the 403 domain_not_verified example is gone");
    assert_eq!(example["code"], "DOMAIN_NOT_VERIFIED");
    serde_json::from_value::<DomainVerification>(example["record"].clone())
        .expect("the example's record no longer decodes");
}
