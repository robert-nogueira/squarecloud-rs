use reqwest::Method;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::{
    errors::{
        DeleteWorkspaceMembersError, GetWorkspaceMembersCodeError,
        PatchWorkspaceMembersError, PostWorkspaceMembersError,
    },
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
};

#[derive(Deserialize)]
pub(crate) struct InviteCode {
    pub code: String,
}

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetWorkspaceMembersCode>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostWorkspaceMembers<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PatchWorkspaceMembers<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteWorkspaceMembers<'static>>()
}

pub(crate) struct GetWorkspaceMembersCode;

impl Endpoint for GetWorkspaceMembersCode {
    type Data = InviteCode;
    type Error = GetWorkspaceMembersCodeError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/workspaces/members/code";

    fn path(&self) -> String {
        "/workspaces/members/code".to_owned()
    }
}

/// `group` is sent as given: a group name or a serialized
/// [`MemberGroup`](crate::types::MemberGroup). `expires_at` is RFC 3339.
pub(crate) struct PostWorkspaceMembers<'a> {
    pub workspace_id: &'a str,
    pub code: &'a str,
    pub group: Value,
    pub expires_at: Option<String>,
}

impl Endpoint for PostWorkspaceMembers<'_> {
    type Data = NoData;
    type Error = PostWorkspaceMembersError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/workspaces/members";

    fn path(&self) -> String {
        "/workspaces/members".to_owned()
    }

    fn body(self) -> Body {
        let mut body = json!({
            "workspaceId": self.workspace_id,
            "code": self.code,
            "group": self.group,
        });
        if let Some(expires_at) = self.expires_at {
            body["expires_at"] = expires_at.into();
        }
        Body::Json(body)
    }
}

/// Sends only the fields that are `Some`; an `expires_at` of `Some(None)`
/// clears the deadline.
pub(crate) struct PatchWorkspaceMembers<'a> {
    pub workspace_id: &'a str,
    pub member_id: &'a str,
    pub group: Option<Value>,
    pub alerts: Option<bool>,
    pub expires_at: Option<Option<String>>,
}

impl Endpoint for PatchWorkspaceMembers<'_> {
    type Data = NoData;
    type Error = PatchWorkspaceMembersError;
    const METHOD: Method = Method::PATCH;
    const PATH: &'static str = "/workspaces/members";

    fn path(&self) -> String {
        "/workspaces/members".to_owned()
    }

    fn body(self) -> Body {
        let mut body = Map::new();
        body.insert("workspaceId".into(), self.workspace_id.into());
        body.insert("memberId".into(), self.member_id.into());
        if let Some(group) = self.group {
            body.insert("group".into(), group);
        }
        if let Some(alerts) = self.alerts {
            body.insert("alerts".into(), alerts.into());
        }
        if let Some(expires_at) = self.expires_at {
            body.insert(
                "expires_at".into(),
                expires_at.map_or(Value::Null, Value::String),
            );
        }
        Body::Json(Value::Object(body))
    }
}

pub(crate) struct DeleteWorkspaceMembers<'a> {
    pub workspace_id: &'a str,
    pub member_id: &'a str,
}

impl Endpoint for DeleteWorkspaceMembers<'_> {
    type Data = NoData;
    type Error = DeleteWorkspaceMembersError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/workspaces/members";

    fn path(&self) -> String {
        "/workspaces/members".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({
            "workspaceId": self.workspace_id,
            "memberId": self.member_id,
        }))
    }
}
