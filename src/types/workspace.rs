use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{http::Client, resources::WorkspaceResource};

/// A member of a SquareCloud workspace.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkspaceMember {
    /// The member's account identifier.
    pub id: String,
    /// The member's display name, or `None` when the API cannot resolve
    /// it (for example, a deleted account).
    pub name: Option<String>,
    /// The permission group assigned to this member: `"owner"`,
    /// `"admin"`, `"maintain"`, `"manager"` or `"view"`.
    pub group: String,
    /// The UTC timestamp when this member joined the workspace.
    #[serde(rename = "joinedAt")]
    pub joined_at: DateTime<Utc>,
    /// When the member's access ends. `None` when it does not expire.
    #[serde(default)]
    pub expires_at: Option<DateTime<Utc>>,
    /// The member's last activity. The API sends it only to the owner and
    /// to active admins; `None` otherwise or when unknown.
    #[serde(default)]
    pub last_active_at: Option<DateTime<Utc>>,
    /// Whether the member gets the workspace alerts. The API sends it only
    /// on the caller's own row and to the owner; `None` otherwise.
    #[serde(default)]
    pub alerts: Option<bool>,
}

/// Summary of an application that belongs to a workspace.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkspaceApp {
    /// The application's unique identifier.
    pub id: String,
    /// The application's display name.
    pub name: String,
    /// A short description of the application.
    pub desc: Option<String>,
    /// RAM allocation in megabytes.
    pub ram: u32,
    /// The programming language or runtime the application uses.
    pub lang: String,
    /// The primary domain assigned by SquareCloud, if any.
    pub domain: Option<String>,
    /// A custom domain configured by the owner, if any.
    pub custom: Option<String>,
}

/// Full details for a SquareCloud workspace.
///
/// Returned by [`Client::all_workspaces`](crate::Client::all_workspaces) and
/// [`WorkspaceResource::info`](crate::resources::WorkspaceResource::info). To
/// obtain a [`WorkspaceResource`] handle from this value, call
/// [`into_resource`](WorkspaceInfo::into_resource).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkspaceInfo {
    /// The workspace's unique identifier.
    pub id: String,
    /// The workspace's display name.
    pub name: String,
    /// The account identifier of the workspace owner.
    pub owner: String,
    /// All current members of the workspace.
    #[serde(default)]
    pub members: Vec<WorkspaceMember>,
    /// All applications currently assigned to the workspace.
    #[serde(default)]
    pub applications: Vec<WorkspaceApp>,
    /// The UTC timestamp when the workspace was created.
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    /// The owner's databases shared with the workspace.
    #[serde(default)]
    pub databases: Vec<WorkspaceDatabase>,
    /// The icon the owner chose. `None` when none was set.
    #[serde(default)]
    pub icon: Option<WorkspaceIcon>,
    /// What the owner's plan gives the members. The API sends it only
    /// from [`WorkspaceResource::info`](crate::resources::WorkspaceResource::info).
    #[serde(default)]
    pub owner_features: Option<OwnerFeatures>,
}

/// A database shared with a workspace, in [`WorkspaceInfo::databases`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkspaceDatabase {
    /// The database's unique identifier.
    pub id: String,
    /// The database's display name.
    pub name: String,
    /// The database engine (e.g. `"postgres"`, `"mysql"`).
    #[serde(rename = "type")]
    pub db_type: String,
    /// RAM allocation in megabytes.
    pub ram: u32,
}

/// A workspace's icon, in [`WorkspaceInfo::icon`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkspaceIcon {
    /// The icon's name (e.g. `"rocket"`, `"database"`).
    #[serde(default)]
    pub name: Option<String>,
    /// The icon's colour (e.g. `"blue"`, `"teal"`).
    #[serde(default)]
    pub color: Option<String>,
}

/// What a workspace owner's plan gives the members, in
/// [`WorkspaceInfo::owner_features`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OwnerFeatures {
    /// Whether members can see the network analytics of shared
    /// applications.
    #[serde(default)]
    pub network_analytics: bool,
    /// Whether members can see the workspace activity.
    #[serde(default)]
    pub activity: bool,
}

impl WorkspaceInfo {
    /// Converts this value into a [`WorkspaceResource`] handle bound to `api`.
    pub fn into_resource(&self, api: Client) -> WorkspaceResource {
        WorkspaceResource::new(api, &self.id)
    }
}

/// A workspace as returned right after creation.
///
/// Returned by [`Client::create_workspace`](crate::Client::create_workspace).
/// The API answers with only the id and name; call
/// [`WorkspaceResource::info`](crate::resources::WorkspaceResource::info)
/// on [`into_resource`](NewWorkspace::into_resource) for the rest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NewWorkspace {
    /// The workspace's unique identifier.
    pub id: String,
    /// The workspace's display name, as sent; `None` if the API omits it.
    #[serde(default)]
    pub name: Option<String>,
}

impl NewWorkspace {
    /// Converts this value into a [`WorkspaceResource`] handle bound to `api`.
    pub fn into_resource(&self, api: Client) -> WorkspaceResource {
        WorkspaceResource::new(api, &self.id)
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::{NewWorkspace, WorkspaceInfo};
    use crate::http::Client;

    #[test]
    fn into_resource_binds_correct_id() {
        let ws = WorkspaceInfo {
            id: "ws-abc".to_string(),
            name: "test".to_string(),
            owner: "owner-id".to_string(),
            members: vec![],
            applications: vec![],
            created_at: Utc::now(),
            databases: vec![],
            icon: None,
            owner_features: None,
        };
        let resource = ws.into_resource(Client::new("test"));
        assert_eq!(resource.id, "ws-abc");
    }

    #[test]
    fn new_workspace_into_resource_binds_correct_id() {
        let ws = NewWorkspace {
            id: "ws-new".to_string(),
            name: Some("test".to_string()),
        };
        assert_eq!(ws.into_resource(Client::new("test")).id, "ws-new");
    }
}
