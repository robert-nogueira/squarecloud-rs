use crate::{
    http::{
        Client,
        endpoints::{
            apps::GetAppsStatus,
            databases::GetDatabasesStatus,
            workspaces::{
                DeleteWorkspaces, DeleteWorkspacesLeave, GetWorkspace,
                PatchWorkspaces,
            },
        },
        errors::{
            ApiError, DeleteWorkspacesError, DeleteWorkspacesLeaveError,
            GetAppsStatusError, GetDatabasesStatusError, GetWorkspaceError,
            PatchWorkspacesError,
        },
    },
    types::{
        RuntimeStatsListItem, UpdatedWorkspace, WorkspaceInfo, WorkspaceUpdate,
    },
};

/// A handle to a specific SquareCloud workspace.
///
/// Obtain a `WorkspaceResource` by calling [`Client::workspace`] with the
/// workspace ID, or via
/// [`WorkspaceInfo::into_resource`](crate::types::WorkspaceInfo::into_resource).
///
/// Methods are spread across multiple `impl` blocks in submodules:
///
/// | Source file | Methods |
/// |-------------|---------|
/// | `resource.rs` | info, update, apps and databases status, leave, delete |
/// | `databases.rs` | shared databases |
/// | `applications.rs` | app membership |
/// | `members.rs` | invite and member management |
pub struct WorkspaceResource {
    /// The workspace's unique identifier.
    pub id: String,
    pub(crate) client: Client,
}

impl WorkspaceResource {
    /// Creates a new `WorkspaceResource` bound to the given client and
    /// workspace ID.
    ///
    /// Prefer [`Client::workspace`] over calling this directly.
    pub fn new(http: Client, id: &str) -> Self {
        Self {
            client: http,
            id: id.to_string(),
        }
    }

    /// Returns metadata about the workspace, including its member list and
    /// application list.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn info(
        &self,
    ) -> Result<WorkspaceInfo, ApiError<GetWorkspaceError>> {
        self.client
            .send(GetWorkspace {
                workspace_id: &self.id,
            })
            .await
    }

    /// Renames the workspace and/or changes its icon: what `update` sets and
    /// nothing else. Only the owner can update it.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the name or icon is invalid,
    /// the update sets nothing, or the caller is not the owner.
    pub async fn update(
        &self,
        update: WorkspaceUpdate,
    ) -> Result<UpdatedWorkspace, ApiError<PatchWorkspacesError>> {
        self.client
            .send(PatchWorkspaces {
                workspace_id: &self.id,
                update,
            })
            .await
    }

    /// Returns the runtime status of the applications shared in this
    /// workspace, like [`Client::all_apps_status`] limited to them.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn apps_status(
        &self,
    ) -> Result<Vec<RuntimeStatsListItem>, ApiError<GetAppsStatusError>> {
        self.client
            .send(GetAppsStatus {
                workspace_id: Some(&self.id),
            })
            .await
    }

    /// Returns the runtime status of the databases shared in this
    /// workspace, like [`Client::all_database_status`] limited to them.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn databases_status(
        &self,
    ) -> Result<Vec<RuntimeStatsListItem>, ApiError<GetDatabasesStatusError>>
    {
        self.client
            .send(GetDatabasesStatus {
                workspace_id: Some(&self.id),
            })
            .await
    }

    /// Removes the authenticated account from the workspace.
    ///
    /// Returns `Ok(true)` on success. The owner of a workspace cannot leave
    /// it; use [`delete`](WorkspaceResource::delete) instead.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the account is the owner or is
    /// not a member.
    pub async fn leave(
        &self,
    ) -> Result<bool, ApiError<DeleteWorkspacesLeaveError>> {
        self.client
            .send(DeleteWorkspacesLeave {
                workspace_id: &self.id,
            })
            .await
            .map(|_| true)
    }

    /// Permanently deletes the workspace and all member and application
    /// associations.
    ///
    /// Only the workspace owner can delete the workspace. This action cannot
    /// be undone. Returns `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the authenticated account is
    /// not the owner.
    pub async fn delete(
        &self,
    ) -> Result<bool, ApiError<DeleteWorkspacesError>> {
        self.client
            .send(DeleteWorkspaces {
                workspace_id: &self.id,
            })
            .await
            .map(|_| true)
    }
}
