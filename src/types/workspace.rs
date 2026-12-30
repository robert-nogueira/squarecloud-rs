use jiff::Timestamp;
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
    pub joined_at: Timestamp,
    /// When the member's access ends. `None` when it does not expire.
    #[serde(default)]
    pub expires_at: Option<Timestamp>,
    /// The member's last activity. The API sends it only to the owner and
    /// to active admins; `None` otherwise or when unknown.
    #[serde(default)]
    pub last_active_at: Option<Timestamp>,
    /// Whether the member gets the workspace alerts. The API sends it only
    /// on the caller's own row and to the owner; `None` otherwise.
    #[serde(default)]
    pub alerts: Option<bool>,
    /// Whether the member has two-factor authentication on. The API sends
    /// it only to the owner, from
    /// [`WorkspaceResource::info`](crate::resources::WorkspaceResource::info);
    /// `None` otherwise.
    #[serde(default)]
    pub two_factor: Option<bool>,
}

/// A permission group a workspace member can be given.
///
/// The owner's own group (`"owner"`) cannot be assigned, so it has no
/// variant here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum MemberGroup {
    /// Read-only access.
    View,
    /// Monitoring and lifecycle control (start, stop, restart).
    Manager,
    /// Developer access: commits, app actions, files, DNS, cache,
    /// environment variables, and creating and listing snapshots.
    Maintain,
    /// Full management, like the owner.
    Admin,
}

/// The changes to make to a workspace member, for
/// [`WorkspaceResource::update_member`].
///
/// Only what is set is sent; the rest of the member stays as it is. The
/// API rejects an update that sets nothing.
///
/// ```
/// use squarecloud::types::{MemberGroup, MemberUpdate};
///
/// let update = MemberUpdate::new().group(MemberGroup::Admin).no_expiry();
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct MemberUpdate {
    pub(crate) group: Option<MemberGroup>,
    pub(crate) alerts: Option<bool>,
    /// `Some(None)` removes the deadline.
    pub(crate) expires_at: Option<Option<Timestamp>>,
}

impl MemberUpdate {
    /// An update that changes nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the member to `group`.
    #[must_use]
    pub fn group(mut self, group: MemberGroup) -> Self {
        self.group = Some(group);
        self
    }

    /// Turns the workspace alerts on or off for the member. A member who is
    /// not the owner can only turn their own alerts off.
    #[must_use]
    pub fn alerts(mut self, on: bool) -> Self {
        self.alerts = Some(on);
        self
    }

    /// Ends the member's access at `at`, which must be in the future and at
    /// most 365 days ahead.
    #[must_use]
    pub fn expires_at(mut self, at: impl Into<Timestamp>) -> Self {
        self.expires_at = Some(Some(at.into()));
        self
    }

    /// Removes the member's deadline: the access no longer expires.
    #[must_use]
    pub fn no_expiry(mut self) -> Self {
        self.expires_at = Some(None);
        self
    }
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
    pub created_at: Timestamp,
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
    /// Whether members need two-factor authentication on their account to
    /// use the workspace. Without it, everything that goes through the
    /// workspace answers `TWO_FACTOR_REQUIRED`; the owner is never locked
    /// out. Only the dashboard can change it.
    #[serde(default)]
    pub require_2fa: bool,
    /// Why the caller cannot use the workspace, in the list from
    /// [`Client::all_workspaces`](crate::Client::all_workspaces). Its
    /// `applications` and `databases` then come empty; the caller is still
    /// a member and can leave. `None` when nothing is locked.
    #[serde(default)]
    pub locked: Option<WorkspaceLock>,
}

/// Why a workspace is locked for the caller, in [`WorkspaceInfo::locked`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum WorkspaceLock {
    /// The workspace requires two-factor authentication and the caller's
    /// account does not have it on.
    TwoFactor,
    /// A reason this version of the crate does not know.
    #[serde(other)]
    Unknown,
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

/// The changes to make to a workspace, for
/// [`WorkspaceResource::update`](crate::resources::WorkspaceResource::update).
///
/// Only what is set is sent. The API rejects an update that sets nothing.
///
/// ```
/// use squarecloud::types::WorkspaceUpdate;
///
/// let update = WorkspaceUpdate::new().name("Bots").icon("robot", "violet");
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceUpdate {
    pub(crate) name: Option<String>,
    /// `Some(None)` clears the icon.
    pub(crate) icon: Option<Option<(String, String)>>,
}

impl WorkspaceUpdate {
    /// An update that changes nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Renames the workspace: 1 to 32 characters (letters with accents,
    /// digits, space, hyphen or underscore).
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the icon. `name` is one of the API's icon names (such as
    /// `"rocket"`, `"database"` or `"robot"`) and `color` one of `"blue"`,
    /// `"violet"`, `"pink"`, `"red"`, `"orange"`, `"amber"`, `"green"` or
    /// `"teal"`; anything else is refused with
    /// [`PatchWorkspacesError::InvalidIcon`](crate::errors::PatchWorkspacesError::InvalidIcon).
    #[must_use]
    pub fn icon(
        mut self,
        name: impl Into<String>,
        color: impl Into<String>,
    ) -> Self {
        self.icon = Some(Some((name.into(), color.into())));
        self
    }

    /// Removes the icon.
    #[must_use]
    pub fn no_icon(mut self) -> Self {
        self.icon = Some(None);
        self
    }
}

/// A workspace as returned by
/// [`WorkspaceResource::update`](crate::resources::WorkspaceResource::update).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdatedWorkspace {
    /// The workspace's unique identifier.
    pub id: String,
    /// The workspace's display name.
    #[serde(default)]
    pub name: Option<String>,
    /// The workspace's icon, or `None` when it has none.
    #[serde(default)]
    pub icon: Option<WorkspaceIcon>,
    /// Whether members need two-factor authentication, as in
    /// [`WorkspaceInfo::require_2fa`].
    #[serde(default)]
    pub require_2fa: bool,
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
    use jiff::Timestamp;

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
            created_at: Timestamp::now(),
            databases: vec![],
            icon: None,
            owner_features: None,
            require_2fa: false,
            locked: None,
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
