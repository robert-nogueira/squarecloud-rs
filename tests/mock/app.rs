use futures_util::StreamExt;
use jiff::Timestamp;
use serde_json::json;
use squarecloud::errors::{
    DeleteAppDeployGithubAppError, GetAppNetworkAnalyticsError,
    GetAppNetworkDnsError, GetAppNetworkErrorsError, GetAppNetworkLogsError,
    GetAppNetworkOutboundError, GetAppNetworkPerformanceError,
    GetAppRealtimeError, PostAppNetworkCustomError,
    PostAppNetworkPurgeCacheError, PostAppSnapshotsRestoreError,
    PostAppStartError,
};
use squarecloud::{
    ApiError, CommitError, LogStream, types::AnalyticsFilters,
    types::CustomDomainAttach, types::DeploySource, types::DnsObservation,
    types::DnsRecordType, types::FileType, types::MetricsRange,
    types::OutboundProtocol, types::OutboundSource, types::RealtimeEvent,
    types::RestoreState, types::SnapshotOrigin,
};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn app_info_matches_uploaded() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "app-123",
                "name": "squarecloud-rs-test",
                "owner": "user-123",
                "cluster": "florida-1",
                "ram": 512,
                "language": "javascript",
                "domain": null,
                "custom": null,
                "desc": "test bot",
                "created_at": "2024-01-01T00:00:00Z"
            }
        })))
        .mount(&server)
        .await;

    let info = client
        .app("app-123")
        .info()
        .await
        .expect("info() should succeed with mocked 200");
    assert_eq!(info.id, "app-123");
    assert_eq!(info.name, "squarecloud-rs-test");
    assert_eq!(info.ram, 512);
    assert!(!info.language.is_empty());
    assert_eq!(info.description.as_deref(), Some("test bot"));
    assert_eq!(info.created_at.to_string(), "2024-01-01T00:00:00Z");
}

#[tokio::test]
async fn app_status_returns_runtime_stats() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "cpu": "2.5%",
                "ram": "128/512MB",
                "status": "running",
                "running": true,
                "restoring": true,
                "storage": "50MB",
                "network": { "total": "1MB", "now": "0KB" },
                "uptime": 1700000000000i64
            }
        })))
        .mount(&server)
        .await;

    let status = client
        .app("app-123")
        .status()
        .await
        .expect("status() should succeed with mocked running state");
    assert!(!status.cpu.is_empty());
    assert!(!status.ram.is_empty());
    assert!(!status.status.is_empty());
    assert!(!status.storage.is_empty());
    assert!(status.uptime.is_some());
    assert!(status.restoring);
}

#[tokio::test]
async fn app_status_stopped() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "cpu": "0%",
                "ram": "0MB",
                "status": "exited",
                "running": false,
                "storage": "50MB",
                "network": { "total": "0MB", "now": "0KB" },
                "uptime": null
            }
        })))
        .mount(&server)
        .await;

    let status = client
        .app("app-123")
        .status()
        .await
        .expect("status() should succeed with mocked stopped state");
    assert!(!status.running);
    assert!(status.uptime.is_none());
}

#[tokio::test]
async fn app_logs_returns_string() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/logs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "logs": "Server started on port 80\n" }
        })))
        .mount(&server)
        .await;

    let result = client.app("app-123").logs().await;
    assert!(result.is_ok(), "logs() failed: {:?}", result.err());
}

#[tokio::test]
async fn all_apps_status_includes_shared_app() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                { "id": "app-123", "running": true,  "cpu": "1.2%", "ram": "100MB" },
                { "id": "app-456", "running": false, "cpu": null,   "ram": null }
            ]
        })))
        .mount(&server)
        .await;

    let statuses = client
        .all_apps_status()
        .await
        .expect("all_apps_status() should succeed with mocked vec");
    assert!(
        statuses.iter().any(|s| s.id == "app-123"),
        "app-123 not found in all_apps_status"
    );
    assert!(statuses[1].cpu.is_none());
}

#[tokio::test]
async fn app_envs_crud() {
    let (client, server) = crate::mock_client().await;

    Mock::given(method("POST"))
        .and(path("/apps/app-123/envs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "TEST_KEY": "hello" }
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/apps/app-123/envs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "TEST_KEY": "hello" }
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path("/apps/app-123/envs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "OTHER_KEY": "world" }
        })))
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path("/apps/app-123/envs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {}
        })))
        .mount(&server)
        .await;

    let app = client.app("app-123");
    let envs = std::collections::HashMap::from([(
        "TEST_KEY".to_string(),
        "hello".to_string(),
    )]);

    let after_upsert = app
        .upsert_envs(&envs)
        .await
        .expect("upsert_envs() should succeed with mocked 200");
    assert_eq!(
        after_upsert.get("TEST_KEY").map(String::as_str),
        Some("hello")
    );

    let listed = app
        .list_envs()
        .await
        .expect("list_envs() should succeed with mocked 200");
    assert!(listed.contains_key("TEST_KEY"));

    let overwrite = std::collections::HashMap::from([(
        "OTHER_KEY".to_string(),
        "world".to_string(),
    )]);
    let after_overwrite = app
        .overwrite_envs(&overwrite)
        .await
        .expect("overwrite_envs() should succeed with mocked 200");
    assert!(!after_overwrite.contains_key("TEST_KEY"));
    assert_eq!(
        after_overwrite.get("OTHER_KEY").map(String::as_str),
        Some("world")
    );

    let after_delete = app
        .delete_envs(&["OTHER_KEY".to_string()])
        .await
        .expect("delete_envs() should succeed with mocked 200");
    assert!(!after_delete.contains_key("OTHER_KEY"));
}

#[tokio::test]
async fn app_commit_returns_true() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/commit"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .commit(vec![])
            .await
            .expect("commit() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn app_commit_to_sends_path_query_param() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/commit"))
        .and(query_param("path", "src/routes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .commit_to(vec![], Some("src/routes"))
            .await
            .expect("commit_to() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn app_analytics_returns_analytics() {
    let (client, server) = crate::mock_client().await;
    let item = json!({
        "type": "BR", "visits": 10, "requests": 20,
        "bytes": 1024, "date": "2024-01-01"
    });
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/analytics"))
        .and(query_param("start", "2026-07-08T00:00:00Z"))
        .and(query_param("end", "2026-07-09T00:00:00Z"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "visits": [item], "countries": [item], "devices": [item],
                "os": [item], "browsers": [item], "protocols": [item],
                "methods": [item], "paths": [item], "referers": [item],
                "providers": [item]
            }
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let analytics = client
        .app("app-123")
        .analytics(start, end)
        .await
        .expect("analytics() should succeed with mocked 200");
    assert_eq!(analytics.countries[0].item_type.as_deref(), Some("BR"));
}

#[tokio::test]
async fn app_analytics_reads_items_without_type_or_date() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/analytics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "visits": [{
                    "visits": 3, "requests": 5, "bytes": 100,
                    "bytes_in": 10, "date": "2026-05-21T10:00:00Z"
                }],
                "ips": [{ "type": "203.0.113.45", "visits": 1, "requests": 2, "bytes": 30 }]
            }
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let analytics = client
        .app("app-123")
        .analytics(start, end)
        .await
        .expect("analytics() should succeed with mocked 200");
    assert_eq!(analytics.visits[0].item_type, None);
    assert_eq!(analytics.visits[0].bytes_in, Some(10));
    assert_eq!(analytics.ips[0].bytes_in, None);
    assert_eq!(
        analytics.visits[0].date.as_deref(),
        Some("2026-05-21T10:00:00Z")
    );
    assert_eq!(analytics.ips[0].item_type.as_deref(), Some("203.0.113.45"));
    assert_eq!(analytics.ips[0].date, None);
}

#[tokio::test]
async fn app_analytics_filtered_sends_filters_and_parses_new_breakdowns() {
    let (client, server) = crate::mock_client().await;
    let item = json!({
        "type": "404", "visits": 1, "requests": 2,
        "bytes": 512, "date": "2026-07-16"
    });
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/analytics"))
        .and(query_param("start", "2026-07-08T00:00:00Z"))
        .and(query_param("end", "2026-07-09T00:00:00Z"))
        .and(query_param("country", "BR"))
        .and(query_param("status", "404"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "visits": [item],
                "ips": [item],
                "status_codes": [item],
                "bots": [item],
                "content_types": [item]
            }
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let filters = AnalyticsFilters::new().country("BR").status("404");
    let analytics = client
        .app("app-123")
        .analytics_filtered(start, end, filters)
        .await
        .expect("analytics_filtered() should succeed with mocked 200");
    assert_eq!(analytics.ips.len(), 1);
    assert_eq!(analytics.status_codes[0].item_type.as_deref(), Some("404"));
    assert_eq!(analytics.bots.len(), 1);
    assert_eq!(analytics.content_types[0].bytes, 512);
}

#[tokio::test]
async fn app_analytics_invalid_time_range() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/analytics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "error", "code": "INVALID_TIME_RANGE"
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    match client.app("app-123").analytics(start, end).await {
        Err(ApiError::Service {
            code: GetAppNetworkAnalyticsError::InvalidTimeRange,
        }) => {}
        other => panic!("expected InvalidTimeRange, got {other:?}"),
    }
}

#[tokio::test]
async fn app_dns_records_returns_all_records() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/dns"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                {
                    "type": "txt",
                    "name": "_cf-custom-hostname.example.com",
                    "value": "abc123-4567-89ab-cdef-0123456789ab",
                    "status": "pending",
                    "observed": "stale",
                    "fallback": true
                },
                {
                    "type": "txt",
                    "name": "_acme-challenge.example.com",
                    "value": "AbCdEfGhIjKlMnOpQrStUvWxYz",
                    "status": "pending_validation",
                    "errors": ["TXT record not found"],
                    "observed": "mismatch",
                    "optional": true
                },
                {
                    "type": "cname",
                    "name": "example.com",
                    "value": "cname.squareweb.app",
                    "status": "active"
                },
                {
                    "type": "a",
                    "name": "example.com",
                    "value": "203.0.113.10",
                    "status": "active",
                    "proxied": true
                }
            ]
        })))
        .mount(&server)
        .await;

    let records = client
        .app("app-123")
        .dns_records()
        .await
        .expect("dns_records() should succeed with mocked 200");
    assert_eq!(records.len(), 4);
    assert_eq!(records[0].record_type, DnsRecordType::Txt);
    assert_eq!(records[2].record_type, DnsRecordType::Cname);
    assert_eq!(records[3].record_type, DnsRecordType::Unknown);
    assert!(records[3].proxied);
    assert!(
        !records[2].proxied && !records[2].fallback && !records[2].optional
    );
    assert!(records[2].errors.is_empty());
    assert_eq!(records[2].observed, None);
    assert_eq!(records[1].errors, ["TXT record not found"]);
    assert_eq!(records[1].observed, Some(DnsObservation::Mismatch));
    assert!(records[1].optional);
    assert_eq!(records[0].observed, Some(DnsObservation::Unknown));
    assert!(records[0].fallback);
    assert_eq!(records[2].value, "cname.squareweb.app");
}

#[tokio::test]
async fn app_dns_records_empty_when_hostname_not_registered() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/dns"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": []
        })))
        .mount(&server)
        .await;

    let records = client
        .app("app-123")
        .dns_records()
        .await
        .expect("dns_records() should succeed with mocked 200");
    assert!(records.is_empty());
}

#[tokio::test]
async fn app_dns_records_no_custom_domain() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/dns"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "error", "code": "NO_CUSTOM_DOMAIN"
        })))
        .mount(&server)
        .await;

    match client.app("app-123").dns_records().await {
        Err(ApiError::Service {
            code: GetAppNetworkDnsError::NoCustomDomain,
        }) => {}
        other => panic!("expected NoCustomDomain, got {other:?}"),
    }
}

#[tokio::test]
async fn app_set_custom_domain_returns_true() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/custom"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .set_custom_domain("example.com")
            .await
            .expect("set_custom_domain() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn app_set_custom_domain_maps_two_factor_required() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/custom"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "status": "error", "code": "TWO_FACTOR_REQUIRED"
        })))
        .mount(&server)
        .await;

    match client.app("app-123").set_custom_domain("example.com").await {
        Err(ApiError::Service {
            code: PostAppNetworkCustomError::TwoFactorRequired,
        }) => {}
        other => panic!("expected TwoFactorRequired, got {other:?}"),
    }
}

/// The 403 the API answers the first time an account uses a domain.
fn domain_not_verified() -> serde_json::Value {
    json!({
        "status": "error",
        "code": "DOMAIN_NOT_VERIFIED",
        "message": "Create the TXT record _squarecloud-verify.example.com ...",
        "record": {
            "type": "txt",
            "name": "_squarecloud-verify.example.com",
            "value": "0123456789abcdef0123456789abcdef"
        }
    })
}

#[tokio::test]
async fn app_attach_custom_domain_reports_attached() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/custom"))
        .and(body_json(json!({ "custom": "example.com" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let outcome = client
        .app("app-123")
        .attach_custom_domain("example.com")
        .await
        .expect("attach_custom_domain() should read a success");
    assert_eq!(outcome, CustomDomainAttach::Attached);
}

#[tokio::test]
async fn app_attach_custom_domain_returns_the_record_to_create() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/custom"))
        .respond_with(
            ResponseTemplate::new(403).set_body_json(domain_not_verified()),
        )
        .mount(&server)
        .await;

    let outcome = client
        .app("app-123")
        .attach_custom_domain("example.com")
        .await
        .expect("an unverified domain is not an error");
    let CustomDomainAttach::VerificationRequired(record) = outcome else {
        panic!("expected VerificationRequired, got {outcome:?}");
    };
    assert_eq!(record.record_type, "txt");
    assert_eq!(record.name, "_squarecloud-verify.example.com");
    assert_eq!(record.value, "0123456789abcdef0123456789abcdef");
}

#[tokio::test]
async fn app_attach_custom_domain_without_a_record_is_an_error() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/custom"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "status": "error", "code": "DOMAIN_NOT_VERIFIED"
        })))
        .mount(&server)
        .await;

    match client
        .app("app-123")
        .attach_custom_domain("example.com")
        .await
    {
        Err(ApiError::Service {
            code: PostAppNetworkCustomError::DomainNotVerified,
        }) => {}
        other => panic!("expected DomainNotVerified, got {other:?}"),
    }
}

#[tokio::test]
async fn app_attach_custom_domain_keeps_other_errors() {
    let (client, server) = crate::mock_client().await;
    // A record on another code does not turn it into a verification.
    let mut body = domain_not_verified();
    body["code"] = "UPGRADE_REQUIRED".into();
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/custom"))
        .respond_with(ResponseTemplate::new(403).set_body_json(body))
        .mount(&server)
        .await;

    match client
        .app("app-123")
        .attach_custom_domain("example.com")
        .await
    {
        Err(ApiError::Service {
            code: PostAppNetworkCustomError::UpgradeRequired,
        }) => {}
        other => panic!("expected UpgradeRequired, got {other:?}"),
    }
}

#[tokio::test]
async fn app_attach_custom_domain_keeps_the_status_of_a_proxy_page() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/custom"))
        .respond_with(
            ResponseTemplate::new(502)
                .set_body_string("<html>bad gateway</html>"),
        )
        .mount(&server)
        .await;

    match client
        .app("app-123")
        .attach_custom_domain("example.com")
        .await
    {
        Err(ApiError::Http { status: 502, .. }) => {}
        other => panic!("expected HTTP 502, got {other:?}"),
    }
}

#[tokio::test]
async fn app_network_errors_returns_result() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/errors"))
        .and(query_param("start", "2026-07-08T00:00:00Z"))
        .and(query_param("end", "2026-07-09T00:00:00Z"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "summary": { "total": 5, "by_class": { "5xx": 5 } },
                "by_status": [{ "status": 502, "total": 5 }],
                "timeseries": [],
                "top_paths": [],
                "by_method": {}
            }
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let result = client
        .app("app-123")
        .network_errors(false, start, end)
        .await;
    assert!(
        result.is_ok(),
        "network_errors() failed: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn app_network_errors_reads_the_api_shape() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/errors"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "summary": { "total": 1247, "by_class": { "4xx": 0, "5xx": 1247 } },
                "by_status": [{ "status": 502, "requests": 891 }],
                "timeseries": [{
                    "date": "2026-05-21T10:00:00Z",
                    "buckets": { "502": 120, "504": 30 },
                    "total": 150
                }],
                "top_paths": [{
                    "path": "/api/users/123",
                    "method": null,
                    "total": 450,
                    "by_status": { "504": 38, "502": 412 }
                }, { "path": "/health", "method": "GET", "total": 0 }],
                "by_method": [{ "method": "POST", "total": 810, "by_status": { "502": 800 } }]
            }
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let errors = client
        .app("app-123")
        .network_errors(false, start, end)
        .await
        .expect("network_errors() should succeed with mocked 200");
    assert_eq!(errors.summary.total, 1247);
    assert_eq!(errors.by_status[0].status, 502);
    assert_eq!(errors.by_status[0].total, 891);
    let top = &errors.top_paths[0];
    assert_eq!(top.method, None);
    let counts: Vec<_> =
        top.by_status.iter().map(|c| (c.status, c.total)).collect();
    assert_eq!(counts, [(502, 412), (504, 38)]);
    assert_eq!(errors.top_paths[1].method.as_deref(), Some("GET"));
    assert!(errors.top_paths[1].by_status.is_empty());
}

#[tokio::test]
async fn app_network_errors_without_data_is_empty() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/errors"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {}
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let errors = client
        .app("app-123")
        .network_errors(false, start, end)
        .await
        .expect("network_errors() should succeed on an empty reply");
    assert_eq!(errors.summary.total, 0);
    assert!(errors.by_status.is_empty());
    assert!(errors.top_paths.is_empty());
}

#[tokio::test]
async fn app_network_errors_rejects_a_non_numeric_status() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/errors"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "top_paths": [{
                    "path": "/",
                    "method": "GET",
                    "total": 1,
                    "by_status": { "5xx": 1 }
                }]
            }
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    match client
        .app("app-123")
        .network_errors(false, start, end)
        .await
    {
        Err(ApiError::Transport(e)) => {
            let detail = format!("{e:?}");
            assert!(detail.contains("invalid status code `5xx`"), "{detail}");
        }
        other => panic!("expected a decode error, got {other:?}"),
    }
}

#[tokio::test]
async fn app_network_errors_include_4xx() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/errors"))
        .and(query_param("start", "2026-07-08T00:00:00Z"))
        .and(query_param("end", "2026-07-09T00:00:00Z"))
        .and(query_param("include_4xx", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "summary": { "total": 2, "by_class": { "4xx": 2, "5xx": 0 } },
                "by_status": [],
                "timeseries": [],
                "top_paths": [],
                "by_method": {}
            }
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let result = client.app("app-123").network_errors(true, start, end).await;
    assert!(
        result.is_ok(),
        "network_errors(true) failed: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn app_network_errors_invalid_time_range() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/errors"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "error", "code": "INVALID_TIME_RANGE"
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    match client
        .app("app-123")
        .network_errors(false, start, end)
        .await
    {
        Err(ApiError::Service {
            code: GetAppNetworkErrorsError::InvalidTimeRange,
        }) => {}
        other => panic!("expected InvalidTimeRange, got {other:?}"),
    }
}

#[tokio::test]
async fn app_network_logs_returns_vec() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/logs"))
        .and(query_param("start", "2026-07-08T00:00:00Z"))
        .and(query_param("end", "2026-07-09T00:00:00Z"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [{
                "timestamp": "2024-01-01T00:00:00Z",
                "ip": "1.2.3.4",
                "country": "BR",
                "location": "São Paulo",
                "asn": "AS12345",
                "agent": "curl/8.0",
                "category": "human",
                "mitigated": false,
                "method": "GET",
                "host": "example.com",
                "path": "/",
                "query": null,
                "protocol": "HTTP/2",
                "referer": null,
                "status": 200,
                "contentType": "text/html",
                "cache": "HIT"
            }]
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let result = client.app("app-123").network_logs(start, end).await;
    assert!(result.is_ok(), "network_logs() failed: {:?}", result.err());
}

#[tokio::test]
async fn app_network_logs_sends_a_zoned_window_in_utc_whole_seconds() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/logs"))
        .and(query_param("start", "2026-07-08T03:00:00Z"))
        .and(query_param("end", "2026-07-09T00:00:00Z"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": []
        })))
        .mount(&server)
        .await;

    // Midnight at UTC-3, given with a fraction the query drops.
    let start: Timestamp = "2026-07-08T03:00:00.750Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let start = start
        .to_zoned_datetime(jiff::tz::TimeZone::fixed(jiff::tz::offset(-3)));
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let logs = client
        .app("app-123")
        .network_logs(&start, end)
        .await
        .expect("network_logs() should accept a zoned start");
    assert!(logs.is_empty());
}

#[tokio::test]
async fn app_network_logs_reads_grouped_entries() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/logs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [{
                "timestamp": "2025-12-01T12:00:00.000Z",
                "client": {
                    "ip": "203.0.113.45",
                    "country": "BR",
                    "location": "Brazil",
                    "asn": "12345 - Example ISP",
                    "agent": "Mozilla/5.0",
                    "category": null
                },
                "request": {
                    "mitigated": false,
                    "method": "GET",
                    "host": "my-app.squareweb.app",
                    "path": "/api/users",
                    "query": "?limit=10",
                    "protocol": "HTTP/2",
                    "referer": null
                },
                "response": {
                    "status": 200,
                    "contentType": "application/json",
                    "cache": "MISS"
                }
            }]
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let logs = client
        .app("app-123")
        .network_logs(start, end)
        .await
        .expect("network_logs() should succeed with mocked 200");
    let entry = &logs[0];
    assert_eq!(entry.ip.as_deref(), Some("203.0.113.45"));
    assert_eq!(entry.asn, "12345 - Example ISP");
    assert_eq!(entry.category, None);
    assert!(!entry.mitigated);
    assert_eq!(entry.host, "my-app.squareweb.app");
    assert_eq!(entry.query.as_deref(), Some("?limit=10"));
    assert_eq!(entry.status, 200);
    assert_eq!(entry.content_type.as_deref(), Some("application/json"));
    assert_eq!(entry.cache.as_deref(), Some("MISS"));
}

#[tokio::test]
async fn app_network_logs_rejects_an_entry_in_neither_shape() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/logs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [{ "timestamp": "2025-12-01T12:00:00.000Z" }]
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let result = client.app("app-123").network_logs(start, end).await;
    assert!(
        matches!(result, Err(ApiError::Transport(_))),
        "expected a decode error, got {result:?}"
    );
}

#[tokio::test]
async fn app_network_logs_invalid_time_range() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/logs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "error", "code": "INVALID_TIME_RANGE"
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    match client.app("app-123").network_logs(start, end).await {
        Err(ApiError::Service {
            code: GetAppNetworkLogsError::InvalidTimeRange,
        }) => {}
        other => panic!("expected InvalidTimeRange, got {other:?}"),
    }
}

#[tokio::test]
async fn app_network_performance_returns_result() {
    let (client, server) = crate::mock_client().await;
    let p = json!({ "p50": 10, "p95": 50, "p99": 100 });
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/performance"))
        .and(query_param("start", "2026-07-08T00:00:00Z"))
        .and(query_param("end", "2026-07-09T00:00:00Z"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "summary": { "edge": p, "origin": p, "requests": 1000 },
                "timeseries": [],
                "countries": [],
                "colos": [],
                "slowest_paths": []
            }
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let result = client.app("app-123").network_performance(start, end).await;
    assert!(
        result.is_ok(),
        "network_performance() failed: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn app_network_performance_reads_fractional_and_missing_latencies() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/performance"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "summary": {
                    "edge": { "p50": 12.4, "p95": 80.6, "p99": null },
                    "origin": { "p50": null, "p95": null, "p99": null },
                    "requests": 1000
                },
                "timeseries": [],
                "countries": [{ "type": "BR", "p50": 9.5, "p95": null, "requests": 3 }],
                "colos": [{
                    "type": "GRU",
                    "city": null,
                    "country": null,
                    "p50": 1.2,
                    "p95": 2.8,
                    "requests": 3
                }, {
                    "type": "MIA",
                    "city": "Miami",
                    "country": "US",
                    "p50": 20,
                    "p95": 40,
                    "requests": 1
                }],
                "slowest_paths": [{ "path": "/", "p95": 300.2, "p99": 410.9, "requests": 1 }]
            }
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let perf = client
        .app("app-123")
        .network_performance(start, end)
        .await
        .expect("network_performance() should succeed with mocked 200");
    let edge = &perf.summary.edge;
    assert_eq!((edge.p50, edge.p95, edge.p99), (Some(12), Some(81), None));
    assert_eq!(perf.summary.origin.p50, None);
    assert_eq!(
        (perf.countries[0].p50, perf.countries[0].p95),
        (Some(10), None)
    );
    let colo = &perf.colos[0];
    assert_eq!(
        (colo.city.as_deref(), colo.country.as_deref()),
        (None, None)
    );
    assert_eq!((colo.p50, colo.p95), (Some(1), Some(3)));
    let miami = &perf.colos[1];
    assert_eq!(
        (miami.city.as_deref(), miami.country.as_deref()),
        (Some("Miami"), Some("US"))
    );
    let slowest = &perf.slowest_paths[0];
    assert_eq!((slowest.p95, slowest.p99), (Some(300), Some(411)));
}

#[tokio::test]
async fn app_network_performance_without_data_is_empty() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/performance"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {}
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let perf = client
        .app("app-123")
        .network_performance(start, end)
        .await
        .expect("network_performance() should succeed on an empty reply");
    assert_eq!(perf.summary.requests, 0);
    assert!(perf.timeseries.is_empty());
}

#[tokio::test]
async fn app_network_performance_invalid_time_range() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/performance"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "error", "code": "INVALID_TIME_RANGE"
        })))
        .mount(&server)
        .await;

    let start: Timestamp = "2026-07-09T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    let end: Timestamp = "2026-07-08T00:00:00Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp");
    match client.app("app-123").network_performance(start, end).await {
        Err(ApiError::Service {
            code: GetAppNetworkPerformanceError::InvalidTimeRange,
        }) => {}
        other => panic!("expected InvalidTimeRange, got {other:?}"),
    }
}

#[tokio::test]
async fn app_purge_cache_returns_true() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/purge_cache"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .purge_cache()
            .await
            .expect("purge_cache() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn app_purge_cache_keep_calm() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/purge_cache"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "error", "code": "KEEP_CALM"
        })))
        .mount(&server)
        .await;

    match client.app("app-123").purge_cache().await {
        Err(ApiError::Service {
            code: PostAppNetworkPurgeCacheError::KeepCalm,
        }) => {}
        other => panic!("expected KeepCalm, got {other:?}"),
    }
}

#[tokio::test]
async fn app_metrics_returns_vec() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/metrics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                {
                    "date": "2024-01-01T00:00:00Z",
                    "cpu": 1.2,
                    "ram": 128.0,
                    "net": [1000, 2000]
                }
            ]
        })))
        .mount(&server)
        .await;

    let _ = client
        .app("app-123")
        .metrics()
        .await
        .expect("metrics() should succeed with mocked 200");
}

#[tokio::test]
async fn app_metrics_reads_points_with_missing_fields() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/metrics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                { "date": "2024-01-01T00:00:00Z", "cpu": 1.5, "net": [7] },
                {
                    "date": "2024-01-01T01:00:00Z",
                    "cpu": 2.0,
                    "ram": 64.0,
                    "net": [1, 2],
                    "disk": [3, 4],
                    "storage": 5,
                    "cpu_max": 9.0,
                    "ram_max": 99.0
                }
            ]
        })))
        .mount(&server)
        .await;

    let points = client
        .app("app-123")
        .metrics()
        .await
        .expect("metrics() should succeed with mocked 200");
    assert_eq!(points[0].ram, 0.0);
    assert_eq!(points[0].net, [7, 0]);
    assert_eq!(points[0].disk, None);
    assert_eq!(points[0].storage, None);
    assert_eq!(points[1].net, [1, 2]);
    assert_eq!(points[1].disk, Some([3, 4]));
    assert_eq!(points[1].storage, Some(5));
}

#[tokio::test]
async fn app_restart_returns_true() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/restart"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .restart()
            .await
            .expect("restart() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn success_without_response_is_a_decode_error_not_a_panic() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    match client.app("app-123").info().await {
        Err(ApiError::Transport(e)) => assert!(e.is_decode(), "{e}"),
        other => panic!("expected a decode error, got {other:?}"),
    }
}

#[tokio::test]
async fn action_accepts_success_with_any_response() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "started": true }
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .start()
            .await
            .expect("start() should ignore the response payload")
    );
}

#[tokio::test]
async fn app_start_returns_true() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .start()
            .await
            .expect("start() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn app_start_already_started() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/start"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "error", "code": "CONTAINER_ALREADY_STARTED"
        })))
        .mount(&server)
        .await;

    match client.app("app-123").start().await {
        Err(ApiError::Service {
            code: PostAppStartError::ContainerAlreadyStarted,
        }) => {}
        other => panic!("expected ContainerAlreadyStarted, got {other:?}"),
    }
}

#[tokio::test]
async fn app_stop_returns_true() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/stop"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .stop()
            .await
            .expect("stop() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn app_delete_returns_true() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/apps/app-123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .delete()
            .await
            .expect("delete() should succeed with mocked 200")
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn app_current_deploy_returns_deploy() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/deployments/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "deploy-1",
                "state": "complete",
                "date": "2024-01-01T00:00:00Z",
                "source": "upload",
                "branch": null,
                "files": null
            }
        })))
        .mount(&server)
        .await;

    let deploy = client
        .app("app-123")
        .current_deploy()
        .await
        .expect("current_deploy() should succeed with mocked 200");
    assert_eq!(deploy.id.as_deref(), Some("deploy-1"));
    assert_eq!(deploy.state.as_deref(), Some("complete"));
}

#[tokio::test]
async fn app_deploy_integration_returns_app_and_webhook() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/deployments/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "app": {
                    "id": 1234567,
                    "name": "octocat/hello-world",
                    "branch": "main"
                },
                "webhook": "https://api.squarecloud.app/v2/git/webhook/abc"
            }
        })))
        .mount(&server)
        .await;

    let integration = client
        .app("app-123")
        .deploy_integration()
        .await
        .expect("deploy_integration() should succeed with mocked 200");
    let app = integration.app.expect("app should be present");
    assert_eq!(app.id, Some(1234567));
    assert_eq!(app.name.as_deref(), Some("octocat/hello-world"));
    assert_eq!(app.branch.as_deref(), Some("main"));
    assert_eq!(
        integration.webhook.as_deref(),
        Some("https://api.squarecloud.app/v2/git/webhook/abc")
    );
}

#[tokio::test]
async fn app_deploy_integration_without_integration_is_empty() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/deployments/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "app": { "id": null, "name": null, "branch": null } }
        })))
        .mount(&server)
        .await;

    let integration = client
        .app("app-123")
        .deploy_integration()
        .await
        .expect("deploy_integration() should succeed with mocked 200");
    assert!(integration.app.is_none(), "{integration:?}");
    assert_eq!(integration.webhook, None);
}

#[tokio::test]
async fn app_deploy_integration_reports_an_error_page_with_its_status() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/deployments/current"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<html>"))
        .mount(&server)
        .await;

    let result = client.app("app-123").deploy_integration().await;
    match result {
        Err(ref e @ ApiError::Http { status, ref body }) => {
            assert_eq!((status, body.as_str()), (502, "<html>"));
            // The upstream may have acted before the proxy gave up.
            assert!(!e.is_retryable());
        }
        other => panic!("expected an HTTP error, got {other:?}"),
    }
}

#[tokio::test]
async fn app_deploy_integration_reports_an_undecodable_success() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/deployments/current"))
        .respond_with(ResponseTemplate::new(200).set_body_string("<html>"))
        .mount(&server)
        .await;

    let result = client.app("app-123").deploy_integration().await;
    match result {
        Err(ApiError::Transport(e)) => assert!(e.is_decode(), "{e:?}"),
        other => panic!("expected a decode error, got {other:?}"),
    }
}

#[tokio::test]
async fn app_commit_reports_an_error_page_as_retryable() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/commit"))
        .respond_with(
            ResponseTemplate::new(503).set_body_string("Service Unavailable"),
        )
        .mount(&server)
        .await;

    let err = client
        .app("app-123")
        .commit(vec![])
        .await
        .expect_err("mocked 503 should surface as an error");
    assert!(
        matches!(err, CommitError::Api(ApiError::Http { status: 503, .. })),
        "{err:?}"
    );
    assert!(err.is_retryable());
}

#[tokio::test]
async fn app_list_deploys_flattens_one_list_per_deployment() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/deployments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                [
                    {
                        "id": "deploy-2",
                        "state": "pending",
                        "date": "2026-05-28T21:47:33.608Z",
                        "source": "git"
                    },
                    {
                        "id": "deploy-2",
                        "state": "clone",
                        "date": "2026-05-28T21:47:34.019Z",
                        "branch": "main",
                        "source": "git"
                    }
                ],
                [
                    {
                        "id": "deploy-0",
                        "state": "error",
                        "source": "api",
                        "code": "CLONE_FAILED",
                        "message": "repository not found"
                    },
                    {
                        "id": "deploy-1",
                        "state": "commit",
                        "date": "2026-05-27T10:00:00.000Z",
                        "files": { "added": [], "removed": [], "modified": ["src/index.js"] },
                        "source": "git"
                    }
                ]
            ]
        })))
        .mount(&server)
        .await;

    let deploys = client
        .app("app-123")
        .list_deploys()
        .await
        .expect("list_deploys() should succeed with mocked 200");
    let states: Vec<_> = deploys
        .iter()
        .map(|d| (d.id.as_deref(), d.state.as_deref()))
        .collect();
    assert_eq!(
        states,
        [
            (Some("deploy-2"), Some("clone")),
            (Some("deploy-2"), Some("pending")),
            (Some("deploy-1"), Some("commit")),
            (Some("deploy-0"), Some("error")),
        ]
    );
    assert_eq!(deploys[0].branch.as_deref(), Some("main"));
    let files = deploys[2].files.as_ref().expect("commit event has files");
    assert_eq!(files.modified, ["src/index.js"]);
    assert!(matches!(deploys[2].source, Some(DeploySource::Git)));
    assert!(matches!(deploys[3].source, Some(DeploySource::Unknown)));
    assert_eq!(deploys[3].code.as_deref(), Some("CLONE_FAILED"));
    assert_eq!(deploys[3].message.as_deref(), Some("repository not found"));
    assert_eq!(deploys[2].code, None);
}

#[tokio::test]
async fn app_list_deploys_returns_vec() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/deployments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                {
                    "id": "deploy-1",
                    "state": "complete",
                    "date": "2024-01-01T00:00:00Z",
                    "source": "upload",
                    "branch": null,
                    "files": null
                }
            ]
        })))
        .mount(&server)
        .await;

    let deploys = client
        .app("app-123")
        .list_deploys()
        .await
        .expect("list_deploys() should succeed with mocked 200");
    assert!(!deploys.is_empty());
}

#[tokio::test]
async fn app_set_webhook_integration_returns_url() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/deploy/webhook"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "webhook": "https://api.squarecloud.app/v2/deploy/webhook/abc123" }
        })))
        .mount(&server)
        .await;

    let url = client
        .app("app-123")
        .set_webhook_integration("gh_token".to_string())
        .await
        .expect("set_webhook_integration() should succeed with mocked 200");
    assert!(url.starts_with("https://"));
}

#[tokio::test]
async fn app_remove_webhook_integration_sends_at_sign() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/deploy/webhook"))
        .and(body_json(json!({ "access_token": "@" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .app("app-123")
            .remove_webhook_integration()
            .await
            .expect("remove_webhook_integration() should succeed")
    );
}

#[tokio::test]
async fn app_set_webhook_without_url_in_reply_is_an_error() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/deploy/webhook"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    match client
        .app("app-123")
        .set_webhook_integration("ghp_token".to_string())
        .await
    {
        Err(ApiError::Transport(e)) => assert!(e.is_decode(), "{e}"),
        other => panic!("expected a decode error, got {other:?}"),
    }
}

#[tokio::test]
async fn app_remove_webhook_integration_returns_empty_url() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/deploy/webhook"))
        .and(body_json(json!({ "access_token": "@" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let url = client
        .app("app-123")
        .set_webhook_integration("@".to_string())
        .await
        .expect("removing the webhook should succeed");
    assert!(url.is_empty());
}

#[tokio::test]
async fn app_create_snapshot_without_read_scope_has_empty_url() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/snapshots"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {}
        })))
        .mount(&server)
        .await;

    let snapshot = client
        .app("app-123")
        .create_snapshot()
        .await
        .expect("create_snapshot() should succeed without url and key");
    assert_eq!(snapshot.url, None);
    assert_eq!(snapshot.key, None);
}

#[tokio::test]
async fn app_snapshot_lifecycle() {
    let (client, server) = crate::mock_client().await;

    Mock::given(method("POST"))
        .and(path("/apps/app-123/snapshots"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "url": "https://storage.example.com/snap-123.zip",
                "key": "snap/app-123/snap-123"
            }
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/apps/app-123/snapshots"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                {
                    "name": "snapshot-1",
                    "size": 1024,
                    "modified": "2024-01-01T00:00:00Z",
                    "key": "AWSAccessKeyId=FAKE&Expires=9999&Signature=sig",
                    "version_id": "dead-beef-0000",
                    "url": "https://snapshots.squarecloud.app/app-123.zip?sig",
                    "runtime": "javascript",
                    "origin": "manual"
                }
            ]
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/apps/app-123/snapshots/restore"))
        .and(body_json(json!({
            "snapshotId": "snapshot-1",
            "versionId": "dead-beef-0000"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let app = client.app("app-123");

    let snap = app
        .create_snapshot()
        .await
        .expect("create_snapshot() should succeed with mocked 200");
    assert!(snap.url.is_some_and(|url| !url.is_empty()));
    assert!(snap.key.is_some_and(|key| !key.is_empty()));

    let snapshots = app
        .list_snapshots()
        .await
        .expect("list_snapshots() should succeed with mocked 200");
    assert!(!snapshots.is_empty());

    let first = &snapshots[0];
    assert_eq!(first.version_id, "dead-beef-0000");
    assert_eq!(first.runtime.as_deref(), Some("javascript"));
    assert_eq!(first.origin, Some(SnapshotOrigin::Manual));
    assert!(
        app.restore_snapshot(first.name.clone(), first.version_id.clone())
            .await
            .expect("restore_snapshot() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn app_restore_in_background_returns_processing_code() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/snapshots/restore"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "status": "error",
            "code": "SNAPSHOT_RESTORE_PROCESSING"
        })))
        .mount(&server)
        .await;

    let result = client
        .app("app-123")
        .restore_snapshot("app-123".to_owned(), "v1".to_owned())
        .await;
    match result {
        Err(ApiError::Service {
            code: PostAppSnapshotsRestoreError::SnapshotRestoreProcessing,
        }) => {}
        other => panic!("expected SnapshotRestoreProcessing, got {other:?}"),
    }
}

#[tokio::test]
async fn app_restore_status_reports_running_step() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/snapshots/restore"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "state": "running",
                "step": "unzip",
                "started_at": 1760900000000_i64
            }
        })))
        .mount(&server)
        .await;

    let status = client
        .app("app-123")
        .restore_status()
        .await
        .expect("restore_status() should succeed with mocked 200");
    assert_eq!(status.state, RestoreState::Running);
    assert_eq!(status.step.as_deref(), Some("unzip"));
    assert_eq!(
        status.started_at,
        Timestamp::from_millisecond(1_760_900_000_000).ok()
    );
    assert_eq!(status.finished_at, None);
    assert_eq!(status.code, None);
}

#[tokio::test]
async fn app_file_operations() {
    let (client, server) = crate::mock_client().await;

    Mock::given(method("GET"))
        .and(path("/apps/app-123/files"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                {
                    "name": "index.js",
                    "type": "file",
                    "size": 512,
                    "lastModified": 1704067200000i64
                },
                { "name": "src", "type": "directory" },
                { "name": "current", "type": "symlink" }
            ]
        })))
        .mount(&server)
        .await;

    // Text writes go out as plain UTF-8, without an `encoding` field.
    Mock::given(method("PUT"))
        .and(path("/apps/app-123/files"))
        .and(body_json(json!({
            "path": "/squarecloud_rs_test.txt",
            "content": "hello from squarecloud-rs"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    // Without `encoding=base64` the mock does not match and the read
    // fails, which proves the parameter is sent.
    Mock::given(method("GET"))
        .and(path("/apps/app-123/files/content"))
        .and(query_param("encoding", "base64"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "encoding": "base64",
                "data": "aGVsbG8="
            }
        })))
        .mount(&server)
        .await;

    Mock::given(method("PATCH"))
        .and(path("/apps/app-123/files"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path("/apps/app-123/files"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let app = client.app("app-123");

    let files = app
        .file("/")
        .all_files("/")
        .await
        .expect("all_files() should succeed with mocked 200");
    assert_eq!(files[0].size, Some(512));
    assert_eq!(files[1].size, None);
    assert!(matches!(files[1].file_type, FileType::Directory));
    assert!(matches!(files[2].file_type, FileType::Unknown));

    let handle = app.file("/squarecloud_rs_test.txt");
    assert!(
        handle
            .write("hello from squarecloud-rs")
            .await
            .expect("write() should succeed with mocked 200")
    );

    let content = handle
        .read("/squarecloud_rs_test.txt")
        .await
        .expect("read() should succeed with mocked 200");
    assert_eq!(content.data, b"hello");

    assert!(
        handle
            .move_to("/squarecloud_rs_test_moved.txt")
            .await
            .expect("move_to() should succeed with mocked 200")
    );

    assert!(
        app.file("/squarecloud_rs_test_moved.txt")
            .delete()
            .await
            .expect("delete() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn file_write_bytes_sends_base64() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PUT"))
        .and(path("/apps/app-123/files"))
        .and(body_json(json!({
            "path": "/logo.png",
            "content": "iVBORw==",
            "encoding": "base64"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let written = client
        .app("app-123")
        .file("/logo.png")
        .write_bytes(&[0x89, b'P', b'N', b'G'])
        .await
        .expect("write_bytes() should succeed with mocked 200");
    assert!(written);
}

#[tokio::test]
async fn file_read_with_invalid_base64_is_a_transport_error() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/files/content"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "encoding": "base64", "data": "not base64!" }
        })))
        .mount(&server)
        .await;

    let result = client.app("app-123").file("/a").read("/a").await;
    match result {
        Err(ApiError::Transport(e)) => assert!(e.is_decode(), "{e}"),
        other => panic!("expected a decode error, got {other:?}"),
    }
}

#[tokio::test]
async fn realtime_refused_connection_yields_typed_error() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({
            "status": "error",
            "code": "REALTIME_MAX_CONNECTIONS"
        })))
        .mount(&server)
        .await;

    let stream: squarecloud::resources::RealtimeStream =
        client.app("app-123").realtime();
    let events: Vec<_> = stream.collect().await;
    assert_eq!(events.len(), 1, "{events:?}");
    match &events[0] {
        Err(ApiError::Service {
            code: GetAppRealtimeError::RealtimeMaxConnections,
        }) => {}
        other => panic!("expected RealtimeMaxConnections, got {other:?}"),
    }
}

#[tokio::test]
async fn realtime_refusal_without_envelope_keeps_the_http_status() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(502)
                .set_body_string("<html>Bad Gateway</html>"),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    assert_eq!(events.len(), 1, "{events:?}");
    match &events[0] {
        Err(ApiError::Http { status, body }) => {
            assert_eq!(
                (*status, body.as_str()),
                (502, "<html>Bad Gateway</html>")
            )
        }
        other => panic!("expected a status error, got {other:?}"),
    }
}

#[tokio::test]
async fn realtime_refusal_with_success_envelope_keeps_the_http_status() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    assert_eq!(events.len(), 1, "{events:?}");
    match &events[0] {
        Err(ApiError::Http { status, body }) => {
            assert_eq!(*status, 500);
            assert!(body.contains("success"), "{body}");
        }
        other => panic!("expected a status error, got {other:?}"),
    }
}

#[tokio::test]
async fn realtime_json_error_with_ok_status_is_not_parsed_as_sse() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "error",
            "code": "CONTAINER_NOT_FOUND"
        })))
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    assert_eq!(events.len(), 1, "{events:?}");
    match &events[0] {
        Err(ApiError::Service {
            code: GetAppRealtimeError::ContainerNotFound,
        }) => {}
        other => panic!("expected ContainerNotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn realtime_json_success_with_ok_status_ends_without_events() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    assert!(events.is_empty(), "{events:?}");
}

#[tokio::test]
async fn realtime_unknown_event_is_passed_through() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b"event: metrics\ndata: {\"x\":1}\n\n\
                      event: system\ndata: REALTIME_CONNECTED\n\n"
                        as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    assert_eq!(events.len(), 2, "{events:?}");
    match &events[0] {
        Ok(RealtimeEvent::Unrecognized { event, data }) => {
            assert_eq!(event, "metrics");
            assert_eq!(data, r#"{"x":1}"#);
        }
        other => panic!("expected Unrecognized, got {other:?}"),
    }
    assert!(
        matches!(&events[1], Ok(RealtimeEvent::System(m)) if m == "REALTIME_CONNECTED")
    );
}

#[tokio::test]
async fn realtime_undecodable_status_frame_is_passed_through() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b"event: status\ndata: {\"cpu\":\"not a number\"}\n\n\
                      event: logs\ndata: still streaming\n\n"
                        as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    assert_eq!(events.len(), 2, "{events:?}");
    match &events[0] {
        Ok(RealtimeEvent::Unrecognized { event, data }) => {
            assert_eq!(event, "status");
            assert!(data.contains("not a number"));
        }
        other => panic!("expected Unrecognized, got {other:?}"),
    }
    assert!(matches!(events[1], Ok(RealtimeEvent::Log { .. })));
}

#[tokio::test]
async fn realtime_log_keeps_indentation_and_trailing_spaces() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b"event: logs\ndata:     at foo (bar.js:1)  \n\n"
                        as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    match &events[..] {
        [Ok(RealtimeEvent::Log { line, .. })] => {
            assert_eq!(line, "    at foo (bar.js:1)  ")
        }
        other => panic!("expected one log line, got {other:?}"),
    }
}

#[tokio::test]
async fn realtime_error_event_with_empty_data_ends_the_stream() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b"event: error\ndata:\n\nevent: logs\ndata: never seen\n\n"
                        as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    assert_eq!(events.len(), 1, "{events:?}");
    match &events[0] {
        Err(ApiError::Service {
            code: GetAppRealtimeError::Unknown(raw),
        }) => assert_eq!(raw.as_str(), ""),
        other => panic!("expected an error, got {other:?}"),
    }
}

#[tokio::test]
async fn realtime_event_without_final_blank_line_is_flushed() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b"event: error\ndata: CONTAINER_NOT_FOUND" as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    assert_eq!(events.len(), 1, "{events:?}");
    match &events[0] {
        Err(ApiError::Service {
            code: GetAppRealtimeError::ContainerNotFound,
        }) => {}
        other => panic!("expected ContainerNotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn realtime_problem_json_refusal_is_recognised() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            r#"{"status":"error","code":"CONTAINER_NOT_FOUND"}"#,
            "Application/Problem+JSON; charset=utf-8",
        ))
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;
    match &events[..] {
        [
            Err(ApiError::Service {
                code: GetAppRealtimeError::ContainerNotFound,
            }),
        ] => {}
        other => panic!("expected ContainerNotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn realtime_parses_log_event() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b"event: system\ndata: REALTIME_CONNECTED\n\n\
                      event: logs\ndata: hello from app\n\n"
                        as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;

    assert_eq!(events.len(), 2);
    assert!(matches!(events[0], Ok(RealtimeEvent::System(_))));
    assert!(matches!(events[1], Ok(RealtimeEvent::Log { .. })));
    if let Ok(RealtimeEvent::Log { stream, line }) = &events[1] {
        assert_eq!(line, "hello from app");
        assert_eq!(*stream, LogStream::Stdout);
    }
}

#[tokio::test]
async fn realtime_multiline_data_is_concatenated() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b"event: logs\ndata: line one\ndata: line two\n\n"
                        as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;

    assert_eq!(events.len(), 1);
    if let Ok(RealtimeEvent::Log { line, .. }) = &events[0] {
        assert_eq!(line, "line one\nline two");
    }
}

#[tokio::test]
async fn realtime_comments_are_ignored() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b": ping\n\nevent: logs\ndata: hello\n\n" as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;

    assert_eq!(events.len(), 1);
    assert!(matches!(events[0], Ok(RealtimeEvent::Log { .. })));
}

#[tokio::test]
async fn realtime_status_merges_lean_frames_onto_last_full_frame() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    // ram is fractional on the wire (e.g. 12.98), not a
                    // whole number; regression coverage for the u64 vs f64
                    // bug found probing the real API.
                    b"event: status\n\
                      data: {\"cpu\":12.5,\"cpuLimit\":100,\"ram\":[12.98,512],\"status\":\"running\",\"netIO\":{\"i\":2048,\"o\":4096,\"new\":{\"i\":64,\"o\":128}},\"bIO\":{\"i\":0,\"o\":0},\"uptime\":1716000000000}\n\n\
                      event: status\n\
                      data: {\"cpu\":13.1,\"ram\":[13.14,512],\"netIO\":{\"i\":2176,\"o\":4288,\"new\":{\"i\":72,\"o\":140}},\"bIO\":{\"i\":0,\"o\":0}}\n\n"
                        as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;

    assert_eq!(events.len(), 2);
    let Ok(RealtimeEvent::Status(first)) = &events[0] else {
        panic!("expected a Status event, got: {:?}", events[0]);
    };
    assert_eq!(first.cpu, 12.5);
    assert_eq!(first.cpu_limit, Some(100.0));
    assert_eq!(first.status.as_deref(), Some("running"));
    assert!(first.uptime.is_some());

    let Ok(RealtimeEvent::Status(second)) = &events[1] else {
        panic!("expected a Status event, got: {:?}", events[1]);
    };
    assert_eq!(second.cpu, 13.1);
    assert_eq!(second.ram.used_mb, 13.14);
    // Inherited from the first, complete frame.
    assert_eq!(second.cpu_limit, Some(100.0));
    assert_eq!(second.status.as_deref(), Some("running"));
    assert_eq!(second.uptime, first.uptime);
}

#[tokio::test]
async fn realtime_error_event_terminates_the_stream() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b"event: system\ndata: REALTIME_CONNECTED\n\n\
                      event: error\ndata: CONTAINER_NOT_FOUND\n\n\
                      event: logs\ndata: should never be seen\n\n"
                        as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;

    assert_eq!(events.len(), 2, "the error event must end the stream");
    assert!(matches!(events[0], Ok(RealtimeEvent::System(_))));
    assert!(matches!(
        events[1],
        Err(ApiError::Service {
            code: GetAppRealtimeError::ContainerNotFound
        })
    ));
}

#[tokio::test]
async fn realtime_log_prefix_byte_selects_stream_and_is_stripped() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/realtime"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_bytes(
                    b"event: logs\ndata: \x01stdout line\n\n\
                      event: logs\ndata: \x02stderr line\n\n"
                        as &[u8],
                ),
        )
        .mount(&server)
        .await;

    let events: Vec<_> = client.app("app-123").realtime().collect().await;

    assert_eq!(events.len(), 2);
    let Ok(RealtimeEvent::Log { stream, line }) = &events[0] else {
        panic!("expected a Log event, got: {:?}", events[0]);
    };
    assert_eq!(*stream, LogStream::Stdout);
    assert_eq!(line, "stdout line");

    let Ok(RealtimeEvent::Log { stream, line }) = &events[1] else {
        panic!("expected a Log event, got: {:?}", events[1]);
    };
    assert_eq!(*stream, LogStream::Stderr);
    assert_eq!(line, "stderr line");
}

#[tokio::test]
async fn app_status_raw_reads_plain_numbers() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/status"))
        .and(query_param("rawData", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "cpu": 0.5, "ram": 120.4, "status": "running",
                "running": true, "storage": 52428800,
                "network": { "total": [1000, 2000], "now": [10, 20] },
                "uptime": 1704067200000i64
            }
        })))
        .mount(&server)
        .await;

    let stats = client
        .app("app-123")
        .status_raw()
        .await
        .expect("status_raw() should send rawData and decode numbers");
    assert_eq!(
        (stats.cpu, stats.ram, stats.storage),
        (0.5, 120.4, 52_428_800)
    );
    assert_eq!(stats.network.total, [1000, 2000]);
    assert_eq!(stats.network.now, [10, 20]);
    assert!(!stats.restoring);
    assert_eq!(
        stats.uptime.map(|at| at.as_millisecond()),
        Some(1_704_067_200_000)
    );
}

#[tokio::test]
async fn app_metrics_range_week_reads_hourly_peaks() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/metrics"))
        .and(query_param("range", "7d"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [{
                "date": "2026-12-16T10:00:00Z", "cpu": 1.5, "cpu_max": 9.25,
                "ram": 100.0, "ram_max": 180.5, "net": [1, 2],
                "disk": [3, 4], "storage": 5
            }]
        })))
        .mount(&server)
        .await;

    let points = client
        .app("app-123")
        .metrics_range(MetricsRange::Week)
        .await
        .expect("metrics_range() should send range=7d");
    assert_eq!(points[0].cpu_max, Some(9.25));
    assert_eq!(points[0].ram_max, Some(180.5));
}

#[tokio::test]
async fn app_network_outbound_reads_hosts() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/outbound"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "window": { "from": "2026-12-16T10:00:00Z", "to": null },
                "hosts": [{
                    "host": "gateway.discord.gg", "platform": "discord",
                    "source": "sni", "protocol": "tcp", "connections": 3,
                    "requests_per_second": 0.5, "bytes_out": 2048,
                    "first_seen": "2026-12-16T10:01:00Z",
                    "last_seen": "2026-12-16T10:14:00Z",
                    "destinations": ["162.159.135.234:443"], "approx": false
                }, {
                    "host": "203.0.113.9", "platform": null, "source": "carrier-pigeon",
                    "protocol": null, "connections": 1,
                    "requests_per_second": null, "bytes_out": null,
                    "first_seen": null, "last_seen": null,
                    "destinations": [], "approx": true
                }],
                "other": { "hosts": 2, "connections": 7 },
                "connections_per_minute": [{ "at": "2026-12-16T10:01:00Z", "count": 4 }]
            }
        })))
        .mount(&server)
        .await;

    let outbound = client
        .app("app-123")
        .network_outbound()
        .await
        .expect("network_outbound() should decode the mocked reply");
    assert!(outbound.window.from.is_some());
    assert_eq!(outbound.window.to, None);
    let discord = &outbound.hosts[0];
    assert_eq!(discord.source, Some(OutboundSource::Sni));
    assert_eq!(discord.protocol, Some(OutboundProtocol::Tcp));
    assert_eq!((discord.connections, discord.bytes_out), (3, Some(2048)));
    // A source added later decodes as Unknown instead of failing the reply.
    assert_eq!(outbound.hosts[1].source, Some(OutboundSource::Unknown));
    assert_eq!(outbound.hosts[1].protocol, None);
    assert_eq!((outbound.other.hosts, outbound.other.connections), (2, 7));
    assert_eq!(outbound.connections_per_minute[0].count, 4);
}

#[tokio::test]
async fn app_network_outbound_unavailable() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/app-123/network/outbound"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "status": "error", "code": "OUTBOUND_UNAVAILABLE"
        })))
        .mount(&server)
        .await;

    match client.app("app-123").network_outbound().await {
        Err(ApiError::Service {
            code: GetAppNetworkOutboundError::OutboundUnavailable,
        }) => {}
        other => panic!("expected OutboundUnavailable, got {other:?}"),
    }
}

#[tokio::test]
async fn app_link_github_app_sends_repository_and_branch() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/deploy/github-app"))
        .and(body_json(json!({
            "repositoryName": "octocat/hello-world",
            "repositoryBranch": "main"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "repository": {
                "id": 1296269, "full_name": "Octocat/Hello-World", "branch": "main"
            }}
        })))
        .mount(&server)
        .await;

    let repo = client
        .app("app-123")
        .link_github_app("octocat/hello-world", "main")
        .await
        .expect("link_github_app() should unwrap the repository");
    assert_eq!(repo.id, 1_296_269);
    assert_eq!(repo.full_name, "Octocat/Hello-World");
    assert_eq!(repo.branch, "main");
}

#[tokio::test]
async fn app_unlink_github_app() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/apps/app-123/deploy/github-app"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/apps/app-123/deploy/github-app"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "status": "error", "code": "GIT_NOT_CONFIGURED"
        })))
        .mount(&server)
        .await;

    let app = client.app("app-123");
    assert!(
        app.unlink_github_app()
            .await
            .expect("first unlink succeeds")
    );
    match app.unlink_github_app().await {
        Err(ApiError::Service {
            code: DeleteAppDeployGithubAppError::GitNotConfigured,
        }) => {}
        other => panic!("expected GitNotConfigured, got {other:?}"),
    }
}

#[tokio::test]
async fn app_attach_custom_domain_does_not_read_an_error_status_as_attached() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/custom"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    match client
        .app("app-123")
        .attach_custom_domain("example.com")
        .await
    {
        Err(ApiError::Http { status: 500, .. }) => {}
        other => panic!("expected HTTP 500, got {other:?}"),
    }
}

#[tokio::test]
async fn app_attach_custom_domain_keeps_the_code_of_an_odd_record() {
    let (client, server) = crate::mock_client().await;
    // No `value`: the record is unusable, the code still reaches the caller.
    Mock::given(method("POST"))
        .and(path("/apps/app-123/network/custom"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "status": "error", "code": "DOMAIN_NOT_VERIFIED",
            "record": { "type": "txt", "name": "_squarecloud-verify.example.com" }
        })))
        .mount(&server)
        .await;

    match client
        .app("app-123")
        .attach_custom_domain("example.com")
        .await
    {
        Err(ApiError::Service {
            code: PostAppNetworkCustomError::DomainNotVerified,
        }) => {}
        other => panic!("expected DomainNotVerified, got {other:?}"),
    }
}
