use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, ResponseTemplate};

fn workspace_json() -> serde_json::Value {
    json!({
        "id": "ws-123",
        "name": "My Workspace",
        "owner": "user-123",
        "members": [],
        "applications": [],
        "createdAt": "2024-01-01T00:00:00Z"
    })
}

#[tokio::test]
async fn all_workspaces_returns_vec() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/workspaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [workspace_json()]
        })))
        .mount(&server)
        .await;

    let result = client.all_workspaces().await;
    assert!(
        result.is_ok(),
        "all_workspaces() failed: {:?}",
        result.err()
    );
    assert_eq!(result.expect("all_workspaces() should return vec").len(), 1);
}

#[tokio::test]
async fn workspace_info_returns_info() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/workspaces/ws-123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": workspace_json()
        })))
        .mount(&server)
        .await;

    let info = client
        .workspace("ws-123")
        .info()
        .await
        .expect("info() should succeed with mocked 200");
    assert_eq!(info.id, "ws-123");
    assert_eq!(info.name, "My Workspace");
    assert!(info.databases.is_empty());
    assert!(info.icon.is_none() && info.owner_features.is_none());
}

#[tokio::test]
async fn workspace_info_reads_databases_icon_and_member_details() {
    let (client, server) = crate::mock_client().await;
    let mut workspace = workspace_json();
    workspace["members"] = json!([{
        "id": "user-123",
        "name": "Owner",
        "group": "owner",
        "joinedAt": "2024-01-01T00:00:00Z",
        "expires_at": "2027-01-01T00:00:00Z",
        "last_active_at": null,
        "alerts": true
    }]);
    workspace["databases"] = json!([{
        "id": "db-1",
        "name": "main",
        "type": "mysql",
        "ram": 1024
    }]);
    workspace["icon"] = json!({ "name": "rocket", "color": "teal" });
    workspace["owner_features"] =
        json!({ "network_analytics": true, "activity": false });
    Mock::given(method("GET"))
        .and(path("/workspaces/ws-123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": workspace
        })))
        .mount(&server)
        .await;

    let info = client
        .workspace("ws-123")
        .info()
        .await
        .expect("info() should succeed with mocked 200");
    let owner = &info.members[0];
    assert_eq!(
        owner.expires_at.map(|at| at.to_rfc3339()).as_deref(),
        Some("2027-01-01T00:00:00+00:00")
    );
    assert_eq!(owner.last_active_at, None);
    assert_eq!(owner.alerts, Some(true));
    assert_eq!(info.databases[0].db_type, "mysql");
    assert_eq!(info.databases[0].ram, 1024);
    let icon = info.icon.as_ref().expect("icon was sent");
    assert_eq!(
        (icon.name.as_deref(), icon.color.as_deref()),
        (Some("rocket"), Some("teal"))
    );
    let features = info.owner_features.as_ref().expect("features were sent");
    assert!(features.network_analytics && !features.activity);
}

#[tokio::test]
async fn workspace_info_accepts_member_without_name() {
    let (client, server) = crate::mock_client().await;
    let mut workspace = workspace_json();
    workspace["members"] = json!([
        {
            "id": "user-123",
            "name": "Owner",
            "group": "owner",
            "joinedAt": "2024-01-01T00:00:00Z"
        },
        {
            "id": "user-456",
            "name": null,
            "group": "view",
            "joinedAt": "2024-01-01T00:00:00Z"
        }
    ]);
    Mock::given(method("GET"))
        .and(path("/workspaces/ws-123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": workspace
        })))
        .mount(&server)
        .await;

    let info = client
        .workspace("ws-123")
        .info()
        .await
        .expect("info() should accept a member with a null name");
    assert_eq!(info.members[0].name.as_deref(), Some("Owner"));
    assert_eq!(info.members[1].name, None);
    assert_eq!(info.members[1].expires_at, None);
    assert_eq!(info.members[1].alerts, None);
}

#[tokio::test]
async fn workspace_invite_code_missing_field_is_a_decode_error() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/workspaces/members/code"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {}
        })))
        .mount(&server)
        .await;

    match client.workspace("ws-123").get_invite_code().await {
        Err(squarecloud::ApiError::Transport(e)) => {
            assert!(e.is_decode(), "{e}")
        }
        other => panic!("expected a decode error, got {other:?}"),
    }
}

#[tokio::test]
async fn workspace_get_invite_code() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/workspaces/members/code"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "code": "invite-abc123" }
        })))
        .mount(&server)
        .await;

    let result = client.workspace("ws-123").get_invite_code().await;
    assert!(
        result.is_ok(),
        "get_invite_code() failed: {:?}",
        result.err()
    );
    assert_eq!(
        result.expect("get_invite_code() should return code"),
        "invite-abc123"
    );
}

#[tokio::test]
async fn workspace_invite_member() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/workspaces/members"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let result = client
        .workspace("ws-123")
        .invite_member("invite-abc123", "member")
        .await;
    assert!(result.is_ok(), "invite_member() failed: {:?}", result.err());
    assert!(result.expect("invite_member() should return true"));
}

#[tokio::test]
async fn workspace_remove_member() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/workspaces/members"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let result = client.workspace("ws-123").remove_member("user-456").await;
    assert!(result.is_ok(), "remove_member() failed: {:?}", result.err());
    assert!(result.expect("remove_member() should return true"));
}

#[tokio::test]
async fn workspace_change_member_permissions() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PATCH"))
        .and(path("/workspaces/members"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let result = client
        .workspace("ws-123")
        .change_member_permissions("invite-abc123", "admin")
        .await;
    assert!(
        result.is_ok(),
        "change_member_permissions() failed: {:?}",
        result.err()
    );
    assert!(result.expect("change_member_permissions() should return true"));
}

#[tokio::test]
async fn workspace_add_app() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/workspaces/applications"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let result = client.workspace("ws-123").add_app("app-456").await;
    assert!(result.is_ok(), "add_app() failed: {:?}", result.err());
    assert!(result.expect("add_app() should return true"));
}

#[tokio::test]
async fn workspace_remove_app() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/workspaces/applications"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let result = client.workspace("ws-123").remove_app("app-456").await;
    assert!(result.is_ok(), "remove_app() failed: {:?}", result.err());
    assert!(result.expect("remove_app() should return true"));
}

#[tokio::test]
async fn workspace_leave() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/workspaces/leave"))
        .and(body_json(json!({ "workspaceId": "ws-123" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let result = client.workspace("ws-123").leave().await;
    assert!(result.is_ok(), "leave() failed: {:?}", result.err());
    assert!(result.expect("leave() should return true"));
}

#[tokio::test]
async fn workspace_delete() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/workspaces"))
        .and(body_json(json!({ "workspaceId": "ws-123" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let result = client.workspace("ws-123").delete().await;
    assert!(result.is_ok(), "delete() failed: {:?}", result.err());
    assert!(result.expect("delete() should return true"));
}
