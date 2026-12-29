use reqwest::Method;
use serde_json::json;

use super::Ids;
use crate::{
    errors::{
        DeleteWorkspaceApplicationsError, PostWorkspaceApplicationsError,
    },
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostWorkspaceApplications<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteWorkspaceApplications<'static>>()
}

pub(crate) struct PostWorkspaceApplications<'a> {
    pub workspace_id: &'a str,
    pub apps: Ids<'a>,
}

impl Endpoint for PostWorkspaceApplications<'_> {
    type Data = NoData;
    type Error = PostWorkspaceApplicationsError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/workspaces/applications";

    fn path(&self) -> String {
        "/workspaces/applications".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(self.apps.body(self.workspace_id, "app"))
    }
}

pub(crate) struct DeleteWorkspaceApplications<'a> {
    pub workspace_id: &'a str,
    pub app_id: &'a str,
}

impl Endpoint for DeleteWorkspaceApplications<'_> {
    type Data = NoData;
    type Error = DeleteWorkspaceApplicationsError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/workspaces/applications";

    fn path(&self) -> String {
        "/workspaces/applications".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({
            "workspaceId": self.workspace_id,
            "appId": self.app_id,
        }))
    }
}
