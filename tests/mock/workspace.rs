use serde_json::json;
use squarecloud::jiff::Timestamp;
use squarecloud::types::{
    MemberGroup, MemberUpdate, WorkspaceLock, WorkspaceUpdate,
};
use wiremock::matchers::{body_json, method, path, query_param};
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
        owner.expires_at.map(|at| at.to_string()).as_deref(),
        Some("2027-01-01T00:00:00Z")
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
        .and(body_json(json!({
            "workspaceId": "ws-123",
            "memberId": "member-1",
            "group": "admin"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let result = client
        .workspace("ws-123")
        .change_member_permissions("member-1", "admin")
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

fn deadline() -> Timestamp {
    // The fraction is dropped on the wire.
    "2027-01-01T00:00:00.123456789Z"
        .parse()
        .expect("hardcoded RFC3339 timestamp")
}

#[tokio::test]
async fn workspace_update_member_sends_every_field_set() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PATCH"))
        .and(path("/workspaces/members"))
        .and(body_json(json!({
            "workspaceId": "ws-123",
            "memberId": "member-1",
            "group": "maintain",
            "alerts": false,
            "expires_at": "2027-01-01T00:00:00Z"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let update = MemberUpdate::new()
        .group(MemberGroup::Maintain)
        .alerts(false)
        .expires_at(deadline());
    assert!(
        client
            .workspace("ws-123")
            .update_member("member-1", update)
            .await
            .expect("update_member() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn workspace_update_member_sends_only_what_is_set() {
    let (client, server) = crate::mock_client().await;
    // No group and no alerts; the deadline is removed with null.
    Mock::given(method("PATCH"))
        .and(path("/workspaces/members"))
        .and(body_json(json!({
            "workspaceId": "ws-123",
            "memberId": "member-1",
            "expires_at": null
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .workspace("ws-123")
            .update_member("member-1", MemberUpdate::new().no_expiry())
            .await
            .expect("update_member() should send only expires_at")
    );
}

#[tokio::test]
async fn workspace_invite_member_until_sends_the_deadline() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/workspaces/members"))
        .and(body_json(json!({
            "workspaceId": "ws-123",
            "code": "invite-abc123",
            "group": "view",
            "expires_at": "2027-01-01T00:00:00Z"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .workspace("ws-123")
            .invite_member_until(
                "invite-abc123",
                MemberGroup::View,
                deadline()
            )
            .await
            .expect("invite_member_until() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn workspace_add_apps_sends_the_id_list() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/workspaces/applications"))
        .and(body_json(json!({
            "workspaceId": "ws-123",
            "appIds": ["app-1", "app-2"]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    assert!(
        client
            .workspace("ws-123")
            .add_apps(&["app-1", "app-2"])
            .await
            .expect("add_apps() should succeed with mocked 200")
    );
}

#[tokio::test]
async fn workspace_status_lists_filter_by_workspace() {
    let (client, server) = crate::mock_client().await;
    for route in ["/apps/status", "/databases/status"] {
        Mock::given(method("GET"))
            .and(path(route))
            .and(query_param("workspaceId", "ws-123"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "status": "success",
                "response": [{ "id": "res-1", "running": false }]
            })))
            .mount(&server)
            .await;
    }

    let workspace = client.workspace("ws-123");
    let apps = workspace
        .apps_status()
        .await
        .expect("apps_status() should send workspaceId");
    let databases = workspace
        .databases_status()
        .await
        .expect("databases_status() should send workspaceId");
    assert_eq!(apps[0].id, "res-1");
    assert_eq!(databases[0].id, "res-1");
}

#[tokio::test]
async fn workspace_update_sends_name_and_icon() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PATCH"))
        .and(path("/workspaces"))
        .and(body_json(json!({
            "workspaceId": "ws-123",
            "name": "Bots",
            "icon": { "name": "robot", "color": "violet" }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "ws-123", "name": "Bots",
                "icon": { "name": "robot", "color": "violet" }
            }
        })))
        .mount(&server)
        .await;

    let updated = client
        .workspace("ws-123")
        .update(WorkspaceUpdate::new().name("Bots").icon("robot", "violet"))
        .await
        .expect("update() should decode the updated workspace");
    assert_eq!(updated.name.as_deref(), Some("Bots"));
    assert!(!updated.require_2fa, "absent means not required");
    let icon = updated.icon.expect("the icon was set");
    assert_eq!(icon.name.as_deref(), Some("robot"));
}

#[tokio::test]
async fn workspace_update_clears_the_icon_only() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PATCH"))
        .and(path("/workspaces"))
        .and(body_json(json!({ "workspaceId": "ws-123", "icon": null })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "id": "ws-123", "name": "Bots" }
        })))
        .mount(&server)
        .await;

    let updated = client
        .workspace("ws-123")
        .update(WorkspaceUpdate::new().no_icon())
        .await
        .expect("update() should send only icon: null");
    assert!(updated.icon.is_none());
}

#[tokio::test]
async fn workspace_shares_and_unshares_databases() {
    let (client, server) = crate::mock_client().await;
    for body in [
        json!({ "workspaceId": "ws-123", "databaseId": "db-1" }),
        json!({ "workspaceId": "ws-123", "databaseIds": ["db-1", "db-2"] }),
    ] {
        Mock::given(method("POST"))
            .and(path("/workspaces/databases"))
            .and(body_json(body))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "status": "success"
            })))
            .expect(1)
            .mount(&server)
            .await;
    }
    Mock::given(method("DELETE"))
        .and(path("/workspaces/databases"))
        .and(body_json(
            json!({ "workspaceId": "ws-123", "databaseId": "db-1" }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let workspace = client.workspace("ws-123");
    assert!(
        workspace
            .add_database("db-1")
            .await
            .expect("add_database()")
    );
    assert!(
        workspace
            .add_databases(&["db-1", "db-2"])
            .await
            .expect("add_databases()")
    );
    assert!(
        workspace
            .remove_database("db-1")
            .await
            .expect("remove_database()")
    );
}

#[tokio::test]
async fn all_workspaces_reads_the_two_factor_lock() {
    let (client, server) = crate::mock_client().await;
    let mut locked = workspace_json();
    locked["id"] = "ws-locked".into();
    locked["require_2fa"] = true.into();
    locked["locked"] = "two_factor".into();
    let mut unknown = workspace_json();
    unknown["id"] = "ws-other".into();
    unknown["locked"] = "billing".into();
    Mock::given(method("GET"))
        .and(path("/workspaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": [locked, workspace_json(), unknown]
        })))
        .mount(&server)
        .await;

    let all = client.all_workspaces().await.expect("all_workspaces()");
    assert!(all[0].require_2fa);
    assert_eq!(all[0].locked, Some(WorkspaceLock::TwoFactor));
    // Neither field sent: not required, not locked.
    assert!(!all[1].require_2fa);
    assert_eq!(all[1].locked, None);
    // A reason added later still decodes.
    assert_eq!(all[2].locked, Some(WorkspaceLock::Unknown));
}

#[tokio::test]
async fn workspace_info_reads_each_member_two_factor() {
    let (client, server) = crate::mock_client().await;
    let mut workspace = workspace_json();
    workspace["require_2fa"] = true.into();
    workspace["members"] = json!([
        { "id": "user-123", "name": "Owner", "group": "owner",
          "joinedAt": "2024-01-01T00:00:00Z", "two_factor": true },
        { "id": "user-456", "name": "Dev", "group": "maintain",
          "joinedAt": "2024-01-01T00:00:00Z", "two_factor": false },
        { "id": "user-789", "name": "Guest", "group": "view",
          "joinedAt": "2024-01-01T00:00:00Z" }
    ]);
    Mock::given(method("GET"))
        .and(path("/workspaces/ws-123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": workspace
        })))
        .mount(&server)
        .await;

    let info = client.workspace("ws-123").info().await.expect("info()");
    assert!(info.require_2fa);
    let two_factor: Vec<_> =
        info.members.iter().map(|m| m.two_factor).collect();
    assert_eq!(two_factor, [Some(true), Some(false), None]);
}

#[tokio::test]
async fn workspace_update_reads_require_2fa() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PATCH"))
        .and(path("/workspaces"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "id": "ws-123", "name": "Bots", "require_2fa": true }
        })))
        .mount(&server)
        .await;

    let updated = client
        .workspace("ws-123")
        .update(WorkspaceUpdate::new().name("Bots"))
        .await
        .expect("update()");
    assert!(updated.require_2fa);
}
