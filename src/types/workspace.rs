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
