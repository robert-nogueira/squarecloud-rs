use reqwest::Method;
use serde_json::json;

use crate::{
    errors::{
        GetAppNetworkAnalyticsError, GetAppNetworkDnsError,
        GetAppNetworkErrorsError, GetAppNetworkLogsError,
        GetAppNetworkOutboundError, GetAppNetworkPerformanceError,
        PostAppNetworkCustomError, PostAppNetworkPurgeCacheError,
    },
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
    types::{
        Analytics, AnalyticsFilters, DnsRecord, NetworkErrors,
        NetworkLogEntry, NetworkPerformance, OutboundConnections,
    },
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppNetworkDns<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppNetworkAnalytics<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppNetworkCustom<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppNetworkPurgeCache<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppNetworkOutbound<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppNetworkLogs<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppNetworkErrors<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppNetworkPerformance<'static>>()
}

pub(crate) struct GetAppNetworkDns<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppNetworkDns<'_> {
    type Data = Vec<DnsRecord>;
    type Error = GetAppNetworkDnsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/network/dns";

    fn path(&self) -> String {
        format!("/apps/{}/network/dns", self.app_id)
    }
}

/// `start` and `end` are RFC 3339 timestamps; filters left unset are not sent.
pub(crate) struct GetAppNetworkAnalytics<'a> {
    pub app_id: &'a str,
    pub start: String,
    pub end: String,
    pub filters: &'a AnalyticsFilters,
}

impl Endpoint for GetAppNetworkAnalytics<'_> {
    type Data = Analytics;
    type Error = GetAppNetworkAnalyticsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/network/analytics";

    fn path(&self) -> String {
        format!("/apps/{}/network/analytics", self.app_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        let mut query =
            vec![("start", self.start.clone()), ("end", self.end.clone())];
        for (name, value) in self.filters.entries() {
            if let Some(value) = value {
                query.push((name, value.to_owned()));
            }
        }
        query
    }
}

pub(crate) struct PostAppNetworkCustom<'a> {
    pub app_id: &'a str,
    pub custom: &'a str,
}

impl Endpoint for PostAppNetworkCustom<'_> {
    type Data = NoData;
    type Error = PostAppNetworkCustomError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/network/custom";

    fn path(&self) -> String {
        format!("/apps/{}/network/custom", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "custom": self.custom }))
    }
}

pub(crate) struct PostAppNetworkPurgeCache<'a> {
    pub app_id: &'a str,
}

impl Endpoint for PostAppNetworkPurgeCache<'_> {
    type Data = NoData;
    type Error = PostAppNetworkPurgeCacheError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/network/purge_cache";

    fn path(&self) -> String {
        format!("/apps/{}/network/purge_cache", self.app_id)
    }
}

pub(crate) struct GetAppNetworkOutbound<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppNetworkOutbound<'_> {
    type Data = OutboundConnections;
    type Error = GetAppNetworkOutboundError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/network/outbound";

    fn path(&self) -> String {
        format!("/apps/{}/network/outbound", self.app_id)
    }
}

pub(crate) struct GetAppNetworkLogs<'a> {
    pub app_id: &'a str,
    pub start: String,
    pub end: String,
}

impl Endpoint for GetAppNetworkLogs<'_> {
    type Data = Vec<NetworkLogEntry>;
    type Error = GetAppNetworkLogsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/network/logs";

    fn path(&self) -> String {
        format!("/apps/{}/network/logs", self.app_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        vec![("start", self.start.clone()), ("end", self.end.clone())]
    }
}

pub(crate) struct GetAppNetworkErrors<'a> {
    pub app_id: &'a str,
    pub start: String,
    pub end: String,
    pub include_4xx: bool,
}

impl Endpoint for GetAppNetworkErrors<'_> {
    type Data = NetworkErrors;
    type Error = GetAppNetworkErrorsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/network/errors";

    fn path(&self) -> String {
        format!("/apps/{}/network/errors", self.app_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        let mut query =
            vec![("start", self.start.clone()), ("end", self.end.clone())];
        if self.include_4xx {
            query.push(("include_4xx", "true".to_owned()));
        }
        query
    }
}

pub(crate) struct GetAppNetworkPerformance<'a> {
    pub app_id: &'a str,
    pub start: String,
    pub end: String,
}

impl Endpoint for GetAppNetworkPerformance<'_> {
    type Data = NetworkPerformance;
    type Error = GetAppNetworkPerformanceError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/network/performance";

    fn path(&self) -> String {
        format!("/apps/{}/network/performance", self.app_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        vec![("start", self.start.clone()), ("end", self.end.clone())]
    }
}
