use jiff::Timestamp;
use serde_json::json;

use crate::{
    http::{
        endpoints::workspaces::members::{
            DeleteWorkspaceMembers, GetWorkspaceMembersCode,
            PatchWorkspaceMembers, PostWorkspaceMembers,
        },
        errors::{
            ApiError, DeleteWorkspaceMembersError,
            GetWorkspaceMembersCodeError, PatchWorkspaceMembersError,
            PostWorkspaceMembersError,
        },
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
    ) -> Result<String, ApiError<GetWorkspaceMembersCodeError>> {
        let invite = self.client.send(GetWorkspaceMembersCode).await?;
        Ok(invite.code)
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
    ) -> Result<bool, ApiError<PostWorkspaceMembersError>> {
        self.client
            .send(PostWorkspaceMembers {
                workspace_id: &self.id,
                code,
                group: json!(group),
                expires_at: None,
            })
            .await
            .map(|_| true)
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
    ) -> Result<bool, ApiError<PostWorkspaceMembersError>> {
        self.client
            .send(PostWorkspaceMembers {
                workspace_id: &self.id,
                code,
                group: json!(group),
                expires_at: Some(deadline(expires_at.into())),
            })
            .await
            .map(|_| true)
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
    ) -> Result<bool, ApiError<PatchWorkspaceMembersError>> {
        self.client
            .send(PatchWorkspaceMembers {
                workspace_id: &self.id,
                member_id,
                group: update.group.map(|group| json!(group)),
                alerts: update.alerts,
                expires_at: update.expires_at.map(|at| at.map(deadline)),
            })
            .await
            .map(|_| true)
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
    ) -> Result<bool, ApiError<DeleteWorkspaceMembersError>> {
        self.client
            .send(DeleteWorkspaceMembers {
                workspace_id: &self.id,
                member_id,
            })
            .await
            .map(|_| true)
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
    ) -> Result<bool, ApiError<PatchWorkspaceMembersError>> {
        self.client
            .send(PatchWorkspaceMembers {
                workspace_id: &self.id,
                member_id,
                group: Some(json!(group)),
                alerts: None,
                expires_at: None,
            })
            .await
            .map(|_| true)
    }
}
