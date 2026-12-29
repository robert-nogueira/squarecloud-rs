use serde_json::json;
use squarecloud::errors::GetServiceStatusError;
use squarecloud::{
    ApiError,
    types::{HealthState, IncidentKind, SnapshotOrigin},
};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn service_status_returns_status() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/service/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "operational",
            "message": "All systems normal"
        })))
        .mount(&server)
        .await;

    let status = client
        .service_status()
        .await
        .expect("service_status() should succeed with mocked 200");
    assert!(!status.status.is_empty());
    assert!(!status.message.is_empty());
    assert_eq!(status.checked_at, None);
    assert!(!status.stale);
    assert!(status.components.is_empty() && status.incidents.is_empty());
}

#[tokio::test]
async fn service_status_reads_components_services_and_incidents() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/service/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "degraded",
            "message": "Some systems are degraded",
            "checked_at": "2026-12-16T10:00:00Z",
            "stale": true,
            "components": [{ "name": "Florida", "status": "degraded" }],
            "services": {
                "api": {
                    "name": "API",
                    "status": "operational",
                    "api_latency": {
                        "recent_ms": 42.5,
                        "day_mean_ms": 38.1,
                        "elevated": false
                    }
                }
            },
            "dependencies": {
                "github": {
                    "name": "GitHub",
                    "status": "partial",
                    "summary": "Webhooks are delayed",
                    "unresolved_incidents": 1,
                    "degraded_components": 2
                }
            },
            "incidents": [{
                "type": "maintenance",
                "title": "Database upgrade",
                "status": "maintenance",
                "started_at": "2026-12-16T09:00:00Z",
                "ends_at": null,
                "affected": ["Florida"],
                "update": "In progress",
                "updated_at": "2026-12-16T09:30:00Z"
            }, {
                "type": "postmortem",
                "title": "Old outage",
                "status": "operational",
                "started_at": "2026-12-01T00:00:00Z",
                "affected": []
            }]
        })))
        .mount(&server)
        .await;

    let status = client
        .service_status()
        .await
        .expect("service_status() should succeed with mocked 200");
    assert_eq!(
        status.checked_at.map(|at| at.to_string()).as_deref(),
        Some("2026-12-16T10:00:00Z")
    );
    assert!(status.stale);
    assert_eq!(status.components[0].status, HealthState::Degraded);
    let api = &status.services["api"];
    assert_eq!(api.status, HealthState::Operational);
    let latency = api.api_latency.as_ref().expect("api has latency");
    assert_eq!(latency.recent_ms, Some(42.5));
    assert_eq!(latency.elevated, Some(false));
    let github = &status.dependencies["github"];
    assert_eq!(github.status, HealthState::Unknown);
    assert_eq!(github.summary.as_deref(), Some("Webhooks are delayed"));
    assert_eq!(github.unresolved_incidents, Some(1));
    let maintenance = &status.incidents[0];
    assert_eq!(maintenance.kind, IncidentKind::Maintenance);
    assert_eq!(maintenance.ends_at, None);
    assert_eq!(maintenance.affected, ["Florida"]);
    assert!(maintenance.updated_at.is_some());
    assert_eq!(status.incidents[1].kind, IncidentKind::Unknown);
    assert_eq!(status.incidents[1].update, None);
}

#[tokio::test]
async fn service_status_reports_an_error_page_with_its_status() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/service/status"))
        .respond_with(
            ResponseTemplate::new(504).set_body_string("<html>Timeout</html>"),
        )
        .mount(&server)
        .await;

    let err = client
        .service_status()
        .await
        .expect_err("mocked 504 should surface as an error");
    assert!(
        matches!(err, ApiError::Http { status: 504, ref body } if body == "<html>Timeout</html>"),
        "{err:?}"
    );
}

#[tokio::test]
async fn service_status_error_envelope_maps_to_service_code() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/service/status"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "status": "error",
            "code": "INTERNAL_SERVER_ERROR"
        })))
        .mount(&server)
        .await;

    let err = client
        .service_status()
        .await
        .expect_err("mocked 500 should surface as an error");
    assert!(matches!(
        err,
        ApiError::Service {
            code: GetServiceStatusError::InternalServerError
        }
    ));
}

#[tokio::test]
async fn all_domains_returns_vec() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/domains"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                { "app_id": "app-123", "hostname": "myapp.squareweb.app", "type": "subdomain" }
            ]
        })))
        .mount(&server)
        .await;

    let result = client.all_domains().await;
    assert!(result.is_ok(), "all_domains() failed: {:?}", result.err());
    assert_eq!(result.expect("all_domains() should return vec").len(), 1);
}

#[tokio::test]
async fn load_balancers_returns_groups() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/apps/load-balancers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "limit": 2,
                "balancers": [
                    {
                        "hostname": "example.com",
                        "apps": [
                            { "id": "abc123def456abc123def456", "name": "web-1", "cluster": "suki-cluster" },
                            { "id": "def456abc123def456abc123", "name": "web-2", "cluster": "nasa-cluster" }
                        ]
                    }
                ]
            }
        })))
        .mount(&server)
        .await;

    let result = client.load_balancers().await;
    assert!(
        result.is_ok(),
        "load_balancers() failed: {:?}",
        result.err()
    );
    let lb = result.expect("load_balancers() should return groups");
    assert_eq!(lb.limit, 2);
    assert_eq!(lb.balancers.len(), 1);
    assert_eq!(lb.balancers[0].hostname, "example.com");
    assert_eq!(lb.balancers[0].apps.len(), 2);
    assert_eq!(
        lb.balancers[0].apps[0].cluster.as_deref(),
        Some("suki-cluster")
    );
}

#[tokio::test]
async fn all_database_status_returns_vec() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/databases/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                { "id": "db-123", "running": true, "cpu": "1%", "ram": "64MB" }
            ]
        })))
        .mount(&server)
        .await;

    let result = client.all_database_status().await;
    assert!(
        result.is_ok(),
        "all_database_status() failed: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn all_snapshots_returns_vec() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/users/snapshots"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                {
                    "name": "my-app",
                    "size": 1024,
                    "modified": "2024-01-01T00:00:00Z",
                    "key": "abc123",
                    "version_id": "v1",
                    "url": "https://snapshots.squarecloud.app/my-app.zip?sig",
                    "runtime": null,
                    "origin": null
                },
                {
                    "name": "my-app_python_automatic",
                    "size": 2048,
                    "modified": "2026-10-01T00:00:00Z",
                    "key": "def456",
                    "version_id": "v2",
                    "url": "https://snapshots.squarecloud.app/my-app2.zip?sig",
                    "runtime": "python",
                    "origin": "scheduled-by-something-new"
                }
            ]
        })))
        .mount(&server)
        .await;

    let snapshots = client
        .all_snapshots(None)
        .await
        .expect("all_snapshots() should succeed with mocked 200");
    assert_eq!(snapshots[0].runtime, None);
    assert_eq!(snapshots[0].origin, None);
    assert_eq!(snapshots[1].origin, Some(SnapshotOrigin::Unknown));
}

#[tokio::test]
async fn all_snapshots_with_scope_returns_vec() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/users/snapshots"))
        .and(query_param("scope", "applications"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": []
        })))
        .mount(&server)
        .await;

    let result = client
        .all_snapshots(Some(squarecloud::types::SnapshotScope::Applications))
        .await;
    assert!(
        result.is_ok(),
        "all_snapshots(Some) failed: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn all_workspaces_returns_vec() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/workspaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [
                {
                    "id": "ws-123",
                    "name": "My Workspace",
                    "owner": "user-123",
                    "members": [],
                    "applications": [],
                    "createdAt": "2024-01-01T00:00:00Z"
                }
            ]
        })))
        .mount(&server)
        .await;

    let result = client.all_workspaces().await;
    assert!(
        result.is_ok(),
        "all_workspaces() failed: {:?}",
        result.err()
    );
}

#[tokio::test]
async fn upload_app_returns_uploaded_app() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "app-new",
                "name": "my-app",
                "description": null,
                "subdomain": null,
                "ram": 512,
                "cpu": 0.5,
                "language": { "name": "rust", "version": "1.80" }
            }
        })))
        .mount(&server)
        .await;

    let result = client.upload_app(vec![0u8; 4]).await;
    assert!(result.is_ok(), "upload_app() failed: {:?}", result.err());
    assert_eq!(
        result.expect("upload_app() should return uploaded app").id,
        "app-new"
    );
}

#[tokio::test]
async fn upload_app_reads_domain_as_subdomain() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/apps"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "app-new",
                "name": "my-app",
                "domain": "my-app.squareweb.app",
                "cluster": "florida-free-1",
                "ram": 512,
                "cpu": 0.5,
                "language": { "name": "rust", "version": "1.80" }
            }
        })))
        .mount(&server)
        .await;

    let app = client
        .upload_app(vec![0u8; 4])
        .await
        .expect("upload_app() should succeed with mocked 200");
    assert_eq!(app.subdomain.as_deref(), Some("my-app.squareweb.app"));
    assert_eq!(app.cluster.as_deref(), Some("florida-free-1"));
}

#[tokio::test]
async fn create_database_returns_database() {
    use squarecloud::types::DatabaseType;

    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/databases"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "db-new",
                "name": "my-db",
                "memory": 256,
                "cpu": 1,
                "type": "postgres",
                "password": "secret",
                "certificate": "cert-pem",
                "connection_url": "postgres://localhost/mydb",
                "cluster": "florida-1"
            }
        })))
        .mount(&server)
        .await;

    let result = client
        .create_database(
            "my-db".to_string(),
            256,
            DatabaseType::Postgres,
            "16".to_string(),
        )
        .await;
    assert!(
        result.is_ok(),
        "create_database() failed: {:?}",
        result.err()
    );
    assert_eq!(
        result
            .expect("create_database() should return created database")
            .id,
        "db-new"
    );
}

#[tokio::test]
async fn create_database_accepts_missing_certificate_and_fractional_cpu() {
    use squarecloud::types::DatabaseType;

    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/databases"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "db-new",
                "name": "my-db",
                "memory": 1024,
                "cpu": 0.5,
                "type": "postgres",
                "password": "secret",
                "certificate": null,
                "connection_url": "postgres://localhost/mydb",
                "cluster": "orion-cluster"
            }
        })))
        .mount(&server)
        .await;

    let db = client
        .create_database(
            "my-db".to_string(),
            1024,
            DatabaseType::Postgres,
            "17".to_string(),
        )
        .await
        .expect("create_database() should accept a null certificate");
    assert_eq!(db.certificate, None);
    assert_eq!(db.cpu, 0.5);
}

#[tokio::test]
async fn create_workspace_returns_new_workspace() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/workspaces"))
        .and(body_json(json!({ "name": "my-workspace" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "id": "ws-new", "name": "my-workspace" }
        })))
        .mount(&server)
        .await;

    let result = client.create_workspace("my-workspace".to_string()).await;
    assert!(
        result.is_ok(),
        "create_workspace() failed: {:?}",
        result.err()
    );
    let created =
        result.expect("create_workspace() should return created workspace");
    assert_eq!(created.id, "ws-new");
    assert_eq!(created.name.as_deref(), Some("my-workspace"));
}

#[tokio::test]
async fn create_workspace_without_name_reads_none() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/workspaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "id": "ws-new" }
        })))
        .mount(&server)
        .await;

    let created = client
        .create_workspace("my-workspace".to_string())
        .await
        .expect("create_workspace() should succeed with mocked 200");
    assert_eq!(created.name, None);
}
