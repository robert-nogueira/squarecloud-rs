use crate::http::{
    endpoints::workspaces::{
        Ids,
        databases::{DeleteWorkspaceDatabases, PostWorkspaceDatabases},
    },
    errors::{
        ApiError, DeleteWorkspaceDatabasesError, PostWorkspaceDatabasesError,
    },
};

use super::WorkspaceResource;

impl WorkspaceResource {
    /// Shares the database identified by `database_id` into this workspace.
    ///
    /// Returns `Ok(true)` when it is shared.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the database is already shared
    /// here, does not exist, or the workspace has 100 databases.
    pub async fn add_database(
        &self,
        database_id: &str,
    ) -> Result<bool, ApiError<PostWorkspaceDatabasesError>> {
        self.share_databases(Ids::One(database_id)).await
    }

    /// Shares several databases into this workspace in one request.
    ///
    /// `database_ids` holds 1 to 20 ids; a repeated id counts once. All or
    /// nothing: if one cannot be shared, none is. Returns `Ok(true)` when
    /// they are shared.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if a database is already shared
    /// here or does not exist, or the list is empty or too long.
    pub async fn add_databases(
        &self,
        database_ids: &[&str],
    ) -> Result<bool, ApiError<PostWorkspaceDatabasesError>> {
        self.share_databases(Ids::Many(database_ids)).await
    }

    async fn share_databases(
        &self,
        databases: Ids<'_>,
    ) -> Result<bool, ApiError<PostWorkspaceDatabasesError>> {
        self.client
            .send(PostWorkspaceDatabases {
                workspace_id: &self.id,
                databases,
            })
            .await
            .map(|_| true)
    }

    /// Stops sharing the database identified by `database_id` in this
    /// workspace. The database itself is kept. Returns `Ok(true)` on
    /// success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the database is not shared
    /// here or the caller is not the owner.
    pub async fn remove_database(
        &self,
        database_id: &str,
    ) -> Result<bool, ApiError<DeleteWorkspaceDatabasesError>> {
        self.client
            .send(DeleteWorkspaceDatabases {
                workspace_id: &self.id,
                database_id,
            })
            .await
            .map(|_| true)
    }
}
