use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::{
    Endpoint,
    http::{
        ApiResponse, NoData,
        errors::{ApiError, MemberErrorCode},
    },
    types::{MemberGroup, MemberUpdate},
};

use super::WorkspaceResource;

/// The wire form of a member deadline: RFC 3339 in UTC, fraction dropped.
fn deadline(at: Timestamp) -> String {
    format!("{at:.0}")
}

impl WorkspaceResource {
    /// Retrieves the current invitation code for this workspace.
    ///
    /// The code can be shared with potential members, who join by passing it
    /// to [`invite_member`](WorkspaceResource::invite_member).
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn get_invite_code(
        &self,
    ) -> Result<String, ApiError<MemberErrorCode>> {
        #[derive(Deserialize)]
        struct InviteCode {
            code: String,
        }
        let response: ApiResponse<InviteCode> = self
            .client
            .request_endpoint(Endpoint::get_workspace_invite())
            .await?;
        Ok(response.into_result_t()?.code)
    }

    /// Accepts an invitation and joins this workspace under the given
    /// permission group.
    ///
    /// `code` is the invite code obtained from the workspace owner via
    /// [`get_invite_code`](WorkspaceResource::get_invite_code). `group` is the
    /// permission level assigned to the new member (`"view"`, `"manager"`,
    /// `"maintain"` or `"admin"`). Returns `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the code is invalid or has
    /// expired.
    pub async fn invite_member(
        &self,
        code: &str,
        group: &str,
    ) -> Result<bool, ApiError<MemberErrorCode>> {
        let endpoint = Endpoint::workspace_invite_member();
        let request = endpoint
            .request_builder(&self.client.http_client, &self.client.base_url)
            .json(&json!({
		"workspaceId": self.id,
		"code": code,
		"group": group}))
            .build()?;
        self.client
            .execute_request::<NoData>(request)
            .await?
            .into_bool_result()
    }

    /// Same as [`invite_member`](WorkspaceResource::invite_member), with a
    /// deadline: the member's access ends at `expires_at`, which must be in
    /// the future and at most 365 days ahead.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the code is invalid or has
    /// expired, or the deadline is out of range.
    pub async fn invite_member_until(
        &self,
        code: &str,
        group: MemberGroup,
        expires_at: impl Into<Timestamp>,
    ) -> Result<bool, ApiError<MemberErrorCode>> {
        let endpoint = Endpoint::workspace_invite_member();
        let request = endpoint
            .request_builder(&self.client.http_client, &self.client.base_url)
            .json(&json!({
                "workspaceId": self.id,
                "code": code,
                "group": group,
                "expires_at": deadline(expires_at.into())}))
            .build()?;
        self.client
            .execute_request::<NoData>(request)
            .await?
            .into_bool_result()
    }

    /// Changes the member identified by `member_id`: what `update` sets
    /// (group, alerts, deadline) and nothing else. Returns `Ok(true)` on
    /// success.
    ///
    /// A member may call it on themselves with only
    /// [`alerts`](MemberUpdate::alerts). The workspace owner cannot be
    /// changed.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the member does not exist,
    /// the update sets nothing, or the caller lacks the permission.
    pub async fn update_member(
        &self,
        member_id: &str,
        update: MemberUpdate,
    ) -> Result<bool, ApiError<MemberErrorCode>> {
        let mut body = Map::new();
        body.insert("workspaceId".into(), self.id.clone().into());
        body.insert("memberId".into(), member_id.into());
        if let Some(group) = update.group {
            body.insert("group".into(), json!(group));
        }
        if let Some(alerts) = update.alerts {
            body.insert("alerts".into(), alerts.into());
        }
        if let Some(expires_at) = update.expires_at {
            let value = match expires_at {
                Some(at) => Value::String(deadline(at)),
                None => Value::Null,
            };
            body.insert("expires_at".into(), value);
        }
        let endpoint = Endpoint::workspace_change_member_permissions();
        let request = endpoint
            .request_builder(&self.client.http_client, &self.client.base_url)
            .json(&body)
            .build()?;
        self.client
            .execute_request::<NoData>(request)
            .await?
            .into_bool_result()
    }

    /// Removes the member identified by `member_id` from this workspace.
    ///
    /// Returns `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the member does not exist in
    /// this workspace.
    pub async fn remove_member(
        &self,
        member_id: &str,
    ) -> Result<bool, ApiError<MemberErrorCode>> {
        let endpoint = Endpoint::remove_workspace_member();
        let request = endpoint
            .request_builder(&self.client.http_client, &self.client.base_url)
            .json(&json!({
		"workspaceId": self.id,
		"memberId": member_id}))
            .build()?;
        self.client
            .execute_request::<NoData>(request)
            .await?
            .into_bool_result()
    }

    /// Changes the permission group of an existing workspace member.
    ///
    /// `member_id` identifies the member and `group` is the new permission
    /// level (`"view"`, `"manager"`, `"maintain"` or `"admin"`). Returns
    /// `Ok(true)` on success. [`update_member`](Self::update_member) also
    /// changes the alerts and the deadline, with a typed group.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the member or group is invalid.
    pub async fn change_member_permissions(
        &self,
        member_id: &str,
        group: &str,
    ) -> Result<bool, ApiError<MemberErrorCode>> {
        let endpoint = Endpoint::workspace_change_member_permissions();
        let request = endpoint
            .request_builder(&self.client.http_client, &self.client.base_url)
            .json(&json!({
		"workspaceId": self.id,
		"memberId": member_id,
		"group": group}))
            .build()?;
        self.client
            .execute_request::<NoData>(request)
            .await?
            .into_bool_result()
    }
}
