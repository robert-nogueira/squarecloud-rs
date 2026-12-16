use serde_json::json;

use crate::{
    Endpoint,
    http::{
        NoData,
        errors::{ApiError, WorkspaceErrorCode},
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
    ) -> Result<bool, ApiError<WorkspaceErrorCode>> {
        self.send_databases(json!({
            "workspaceId": self.id,
            "databaseId": database_id}))
            .await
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
    ) -> Result<bool, ApiError<WorkspaceErrorCode>> {
        self.send_databases(json!({
            "workspaceId": self.id,
            "databaseIds": database_ids}))
            .await
    }

    async fn send_databases(
        &self,
        body: serde_json::Value,
    ) -> Result<bool, ApiError<WorkspaceErrorCode>> {
        let endpoint = Endpoint::workspace_add_database();
        let request = endpoint
            .request_builder(&self.client.http_client, &self.client.base_url)
            .json(&body)
            .build()?;
        self.client
            .execute_request::<NoData>(request)
            .await?
            .into_bool_result()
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
    ) -> Result<bool, ApiError<WorkspaceErrorCode>> {
        let endpoint = Endpoint::workspace_remove_database();
        let request = endpoint
            .request_builder(&self.client.http_client, &self.client.base_url)
            .json(&json!({
                "workspaceId": self.id,
                "databaseId": database_id}))
            .build()?;
        self.client
            .execute_request::<NoData>(request)
            .await?
            .into_bool_result()
    }
}
