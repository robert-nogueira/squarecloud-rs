pub mod deploys;
pub mod envs;
pub mod files;
pub mod network;
pub mod snapshots;

use std::borrow::Cow;

use reqwest::{
    Method,
    multipart::{Form, Part},
};

use crate::{
    errors::{
        DeleteAppError, GetAppError, GetAppLogsError, GetAppMetricsError,
        GetAppRealtimeError, GetAppStatusError, GetAppsDomainsError,
        GetAppsLoadBalancersError, GetAppsStatusError, PostAppCommitError,
        PostAppRestartError, PostAppStartError, PostAppStopError,
        PostAppsError,
    },
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
    types::{
        AppDomain, AppInfo, AppLogs, AppMetrics, LoadBalancers, MetricsRange,
        RuntimeStats, RuntimeStatsListItem, RuntimeStatsRaw, UploadedApp,
    },
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostApps>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppsStatus<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppsDomains>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppsLoadBalancers>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetApp<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteApp<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppStatus<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppLogs<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppMetrics<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppRealtime<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppStart<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppRestart<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppStop<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppCommit<'static>>()
}

/// The `file` part of an upload or commit: a ZIP archive.
fn zip_form(bytes: Cow<'static, [u8]>) -> Form {
    Form::new().part(
        "file",
        Part::bytes(bytes)
            .file_name("app.zip")
            .mime_str("application/zip")
            .unwrap(),
    )
}

pub(crate) struct PostApps {
    pub bytes: Cow<'static, [u8]>,
}

impl Endpoint for PostApps {
    type Data = UploadedApp;
    type Error = PostAppsError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps";

    fn path(&self) -> String {
        "/apps".to_owned()
    }

    fn body(self) -> Body {
        Body::Multipart(zip_form(self.bytes))
    }
}

pub(crate) struct GetAppsStatus<'a> {
    pub workspace_id: Option<&'a str>,
}

impl Endpoint for GetAppsStatus<'_> {
    type Data = Vec<RuntimeStatsListItem>;
    type Error = GetAppsStatusError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/status";

    fn path(&self) -> String {
        "/apps/status".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        self.workspace_id
            .map(|id| ("workspaceId", id.to_owned()))
            .into_iter()
            .collect()
    }
}

pub(crate) struct GetAppsDomains;

impl Endpoint for GetAppsDomains {
    type Data = Vec<AppDomain>;
    type Error = GetAppsDomainsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/domains";

    fn path(&self) -> String {
        "/apps/domains".to_owned()
    }
}

pub(crate) struct GetAppsLoadBalancers;

impl Endpoint for GetAppsLoadBalancers {
    type Data = LoadBalancers;
    type Error = GetAppsLoadBalancersError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/load-balancers";

    fn path(&self) -> String {
        "/apps/load-balancers".to_owned()
    }
}

pub(crate) struct GetApp<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetApp<'_> {
    type Data = AppInfo;
    type Error = GetAppError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}";

    fn path(&self) -> String {
        format!("/apps/{}", self.app_id)
    }
}

pub(crate) struct DeleteApp<'a> {
    pub app_id: &'a str,
}

impl Endpoint for DeleteApp<'_> {
    type Data = NoData;
    type Error = DeleteAppError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/apps/{app_id}";

    fn path(&self) -> String {
        format!("/apps/{}", self.app_id)
    }
}

pub(crate) struct GetAppStatus<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppStatus<'_> {
    type Data = RuntimeStats;
    type Error = GetAppStatusError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/status";

    fn path(&self) -> String {
        format!("/apps/{}/status", self.app_id)
    }
}

/// [`GetAppStatus`] with `?rawData=true`, which answers plain numbers.
pub(crate) struct GetAppStatusRaw<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppStatusRaw<'_> {
    type Data = RuntimeStatsRaw;
    type Error = GetAppStatusError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/status";

    fn path(&self) -> String {
        format!("/apps/{}/status", self.app_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        vec![("rawData", "true".to_owned())]
    }
}

pub(crate) struct GetAppLogs<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppLogs<'_> {
    type Data = AppLogs;
    type Error = GetAppLogsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/logs";

    fn path(&self) -> String {
        format!("/apps/{}/logs", self.app_id)
    }
}

pub(crate) struct GetAppMetrics<'a> {
    pub app_id: &'a str,
    pub range: Option<MetricsRange>,
}

impl Endpoint for GetAppMetrics<'_> {
    type Data = Vec<AppMetrics>;
    type Error = GetAppMetricsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/metrics";

    fn path(&self) -> String {
        format!("/apps/{}/metrics", self.app_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        self.range
            .map(|range| ("range", range.as_str().to_owned()))
            .into_iter()
            .collect()
    }
}

/// An event stream rather than an envelope; read through
/// [`Client::execute`](crate::Client).
pub(crate) struct GetAppRealtime<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppRealtime<'_> {
    type Data = NoData;
    type Error = GetAppRealtimeError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/realtime";

    fn path(&self) -> String {
        format!("/apps/{}/realtime", self.app_id)
    }
}

pub(crate) struct PostAppStart<'a> {
    pub app_id: &'a str,
}

impl Endpoint for PostAppStart<'_> {
    type Data = NoData;
    type Error = PostAppStartError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/start";

    fn path(&self) -> String {
        format!("/apps/{}/start", self.app_id)
    }
}

pub(crate) struct PostAppRestart<'a> {
    pub app_id: &'a str,
}

impl Endpoint for PostAppRestart<'_> {
    type Data = NoData;
    type Error = PostAppRestartError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/restart";

    fn path(&self) -> String {
        format!("/apps/{}/restart", self.app_id)
    }
}

pub(crate) struct PostAppStop<'a> {
    pub app_id: &'a str,
}

impl Endpoint for PostAppStop<'_> {
    type Data = NoData;
    type Error = PostAppStopError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/stop";

    fn path(&self) -> String {
        format!("/apps/{}/stop", self.app_id)
    }
}

pub(crate) struct PostAppCommit<'a> {
    pub app_id: &'a str,
    /// Directory to unpack into; the application root when `None`.
    pub path: Option<&'a str>,
    pub bytes: Cow<'static, [u8]>,
}

impl Endpoint for PostAppCommit<'_> {
    type Data = NoData;
    type Error = PostAppCommitError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/commit";

    fn path(&self) -> String {
        format!("/apps/{}/commit", self.app_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        self.path
            .map(|path| ("path", path.to_owned()))
            .into_iter()
            .collect()
    }

    fn body(self) -> Body {
        Body::Multipart(zip_form(self.bytes))
    }
}
