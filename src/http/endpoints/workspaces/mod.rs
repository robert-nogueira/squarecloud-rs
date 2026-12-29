pub mod applications;
pub mod databases;
pub mod members;

use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::{
    errors::{
        DeleteWorkspacesError, DeleteWorkspacesLeaveError, GetWorkspaceError,
        GetWorkspacesError, PatchWorkspacesError, PostWorkspacesError,
    },
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
    types::{NewWorkspace, UpdatedWorkspace, WorkspaceInfo, WorkspaceUpdate},
};

/// One resource or several, sent as `<key>Id` or `<key>Ids`.
pub(crate) enum Ids<'a> {
    One(&'a str),
    Many(&'a [&'a str]),
}

impl Ids<'_> {
    /// The body of a share: the workspace plus `appId`/`appIds` (or the
    /// `database` forms, by `key`).
    fn body(&self, workspace_id: &str, key: &str) -> Value {
        match self {
            Ids::One(id) => json!({
                "workspaceId": workspace_id,
                format!("{key}Id"): id,
            }),
            Ids::Many(ids) => json!({
                "workspaceId": workspace_id,
                format!("{key}Ids"): ids,
            }),
        }
    }
}

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetWorkspaces>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostWorkspaces>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PatchWorkspaces<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteWorkspaces<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetWorkspace<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteWorkspacesLeave<'static>>()
}

pub(crate) struct GetWorkspaces;

impl Endpoint for GetWorkspaces {
    type Data = Vec<WorkspaceInfo>;
    type Error = GetWorkspacesError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/workspaces";

    fn path(&self) -> String {
        "/workspaces".to_owned()
    }
}

pub(crate) struct PostWorkspaces {
    pub name: String,
}

impl Endpoint for PostWorkspaces {
    type Data = NewWorkspace;
    type Error = PostWorkspacesError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/workspaces";

    fn path(&self) -> String {
        "/workspaces".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({ "name": self.name }))
    }
}

/// Sends the name and icon only when `update` sets them; a `None` icon
/// clears it.
pub(crate) struct PatchWorkspaces<'a> {
    pub workspace_id: &'a str,
    pub update: WorkspaceUpdate,
}

impl Endpoint for PatchWorkspaces<'_> {
    type Data = UpdatedWorkspace;
    type Error = PatchWorkspacesError;
    const METHOD: Method = Method::PATCH;
    const PATH: &'static str = "/workspaces";

    fn path(&self) -> String {
        "/workspaces".to_owned()
    }

    fn body(self) -> Body {
        let mut body = Map::new();
        body.insert("workspaceId".into(), self.workspace_id.into());
        if let Some(name) = self.update.name {
            body.insert("name".into(), name.into());
        }
        if let Some(icon) = self.update.icon {
            let value = match icon {
                Some((name, color)) => json!({ "name": name, "color": color }),
                None => Value::Null,
            };
            body.insert("icon".into(), value);
        }
        Body::Json(Value::Object(body))
    }
}

pub(crate) struct DeleteWorkspaces<'a> {
    pub workspace_id: &'a str,
}

impl Endpoint for DeleteWorkspaces<'_> {
    type Data = NoData;
    type Error = DeleteWorkspacesError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/workspaces";

    fn path(&self) -> String {
        "/workspaces".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({ "workspaceId": self.workspace_id }))
    }
}

pub(crate) struct GetWorkspace<'a> {
    pub workspace_id: &'a str,
}

impl Endpoint for GetWorkspace<'_> {
    type Data = WorkspaceInfo;
    type Error = GetWorkspaceError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/workspaces/{workspace_id}";

    fn path(&self) -> String {
        format!("/workspaces/{}", self.workspace_id)
    }
}

pub(crate) struct DeleteWorkspacesLeave<'a> {
    pub workspace_id: &'a str,
}

impl Endpoint for DeleteWorkspacesLeave<'_> {
    type Data = NoData;
    type Error = DeleteWorkspacesLeaveError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/workspaces/leave";

    fn path(&self) -> String {
        "/workspaces/leave".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({ "workspaceId": self.workspace_id }))
    }
}
