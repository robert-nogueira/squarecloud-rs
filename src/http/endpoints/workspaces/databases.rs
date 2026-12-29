use reqwest::Method;
use serde_json::json;

use super::Ids;
use crate::{
    errors::{DeleteWorkspaceDatabasesError, PostWorkspaceDatabasesError},
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostWorkspaceDatabases<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteWorkspaceDatabases<'static>>()
}

pub(crate) struct PostWorkspaceDatabases<'a> {
    pub workspace_id: &'a str,
    pub databases: Ids<'a>,
}

impl Endpoint for PostWorkspaceDatabases<'_> {
    type Data = NoData;
    type Error = PostWorkspaceDatabasesError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/workspaces/databases";

    fn path(&self) -> String {
        "/workspaces/databases".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(self.databases.body(self.workspace_id, "database"))
    }
}

pub(crate) struct DeleteWorkspaceDatabases<'a> {
    pub workspace_id: &'a str,
    pub database_id: &'a str,
}

impl Endpoint for DeleteWorkspaceDatabases<'_> {
    type Data = NoData;
    type Error = DeleteWorkspaceDatabasesError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/workspaces/databases";

    fn path(&self) -> String {
        "/workspaces/databases".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({
            "workspaceId": self.workspace_id,
            "databaseId": self.database_id,
        }))
    }
}
