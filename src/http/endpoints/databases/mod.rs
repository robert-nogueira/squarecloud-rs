pub mod credentials;
pub mod snapshots;

use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::{
    errors::{
        DeleteDatabaseError, GetDatabaseError, GetDatabaseMetricsError,
        GetDatabaseStatusError, GetDatabasesStatusError, PatchDatabaseError,
        PostDatabaseStartError, PostDatabaseStopError, PostDatabasesError,
    },
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
    types::{
        Database, DatabaseInfo, DatabaseMetrics, DatabaseType, MetricsRange,
        RuntimeStats, RuntimeStatsListItem, RuntimeStatsRaw,
    },
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostDatabases>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetDatabasesStatus<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetDatabase<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PatchDatabase<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteDatabase<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostDatabaseStart<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostDatabaseStop<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetDatabaseStatus<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetDatabaseMetrics<'static>>()
}

pub(crate) struct PostDatabases {
    pub name: String,
    pub memory: u32,
    pub r#type: DatabaseType,
    pub version: String,
}

impl Endpoint for PostDatabases {
    type Data = Database;
    type Error = PostDatabasesError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/databases";

    fn path(&self) -> String {
        "/databases".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({
            "name": self.name,
            "memory": self.memory,
            "type": self.r#type,
            "version": self.version,
        }))
    }
}

pub(crate) struct GetDatabasesStatus<'a> {
    pub workspace_id: Option<&'a str>,
}

impl Endpoint for GetDatabasesStatus<'_> {
    type Data = Vec<RuntimeStatsListItem>;
    type Error = GetDatabasesStatusError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/databases/status";

    fn path(&self) -> String {
        "/databases/status".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        self.workspace_id
            .map(|id| ("workspaceId", id.to_owned()))
            .into_iter()
            .collect()
    }
}

pub(crate) struct GetDatabase<'a> {
    pub database_id: &'a str,
}

impl Endpoint for GetDatabase<'_> {
    type Data = DatabaseInfo;
    type Error = GetDatabaseError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/databases/{database_id}";

    fn path(&self) -> String {
        format!("/databases/{}", self.database_id)
    }
}

/// Sends only the fields that are `Some`.
pub(crate) struct PatchDatabase<'a> {
    pub database_id: &'a str,
    pub name: Option<&'a str>,
    pub ram: Option<u32>,
}

impl Endpoint for PatchDatabase<'_> {
    type Data = NoData;
    type Error = PatchDatabaseError;
    const METHOD: Method = Method::PATCH;
    const PATH: &'static str = "/databases/{database_id}";

    fn path(&self) -> String {
        format!("/databases/{}", self.database_id)
    }

    fn body(self) -> Body {
        let mut map = Map::new();
        if let Some(name) = self.name {
            map.insert("name".to_owned(), Value::String(name.to_owned()));
        }
        if let Some(ram) = self.ram {
            map.insert("ram".to_owned(), Value::Number(ram.into()));
        }
        Body::Json(Value::Object(map))
    }
}

pub(crate) struct DeleteDatabase<'a> {
    pub database_id: &'a str,
}

impl Endpoint for DeleteDatabase<'_> {
    type Data = NoData;
    type Error = DeleteDatabaseError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/databases/{database_id}";

    fn path(&self) -> String {
        format!("/databases/{}", self.database_id)
    }
}

pub(crate) struct PostDatabaseStart<'a> {
    pub database_id: &'a str,
}

impl Endpoint for PostDatabaseStart<'_> {
    type Data = NoData;
    type Error = PostDatabaseStartError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/databases/{database_id}/start";

    fn path(&self) -> String {
        format!("/databases/{}/start", self.database_id)
    }
}

pub(crate) struct PostDatabaseStop<'a> {
    pub database_id: &'a str,
}

impl Endpoint for PostDatabaseStop<'_> {
    type Data = NoData;
    type Error = PostDatabaseStopError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/databases/{database_id}/stop";

    fn path(&self) -> String {
        format!("/databases/{}/stop", self.database_id)
    }
}

pub(crate) struct GetDatabaseStatus<'a> {
    pub database_id: &'a str,
}

impl Endpoint for GetDatabaseStatus<'_> {
    type Data = RuntimeStats;
    type Error = GetDatabaseStatusError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/databases/{database_id}/status";

    fn path(&self) -> String {
        format!("/databases/{}/status", self.database_id)
    }
}

/// [`GetDatabaseStatus`] with `?rawData=true`, which answers plain numbers.
pub(crate) struct GetDatabaseStatusRaw<'a> {
    pub database_id: &'a str,
}

impl Endpoint for GetDatabaseStatusRaw<'_> {
    type Data = RuntimeStatsRaw;
    type Error = GetDatabaseStatusError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/databases/{database_id}/status";

    fn path(&self) -> String {
        format!("/databases/{}/status", self.database_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        vec![("rawData", "true".to_owned())]
    }
}

pub(crate) struct GetDatabaseMetrics<'a> {
    pub database_id: &'a str,
    pub range: Option<MetricsRange>,
}

impl Endpoint for GetDatabaseMetrics<'_> {
    type Data = Vec<DatabaseMetrics>;
    type Error = GetDatabaseMetricsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/databases/{database_id}/metrics";

    fn path(&self) -> String {
        format!("/databases/{}/metrics", self.database_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        self.range
            .map(|range| ("range", range.as_str().to_owned()))
            .into_iter()
            .collect()
    }
}
