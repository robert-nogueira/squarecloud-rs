use std::collections::HashMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Error counts broken down by HTTP class (4xx / 5xx).
///
/// Part of [`NetworkErrorSummary`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NetworkErrorByClass {
    /// Number of 4xx client errors. Present only when `include_4xx` was
    /// set on the request.
    #[serde(rename = "4xx")]
    pub client_errors: Option<u64>,
    /// Number of 5xx server errors.
    #[serde(rename = "5xx")]
    pub server_errors: u64,
}

/// High-level totals for edge errors in the analysis window.
///
/// Part of [`NetworkErrors`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NetworkErrorSummary {
    /// Total error count across all classes.
    pub total: u64,
    /// Breakdown by HTTP error class.
    pub by_class: NetworkErrorByClass,
}

/// Error count for a single HTTP status code.
///
/// Used in [`NetworkErrors::by_status`] and
/// [`NetworkErrorPath::by_status`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NetworkErrorByStatus {
    /// The HTTP status code.
    pub status: u16,
    /// Number of requests that received this status code. The API sends
    /// it as `requests`.
    #[serde(alias = "requests")]
    pub total: u64,
}

/// Error counts within a single time bucket.
///
/// Part of [`NetworkErrors::timeseries`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NetworkErrorTimeseries {
    /// The UTC timestamp that opens this time bucket.
    pub date: Timestamp,
    /// Error count per status code within this bucket, keyed by the status
    /// code as a string (e.g. `"502"`).
    pub buckets: HashMap<String, u64>,
    /// Total errors across all status codes in this bucket.
    pub total: u64,
}

/// Error statistics for a single request path.
///
/// Part of [`NetworkErrors::top_paths`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NetworkErrorPath {
    /// The request URI path.
    pub path: String,
    /// The HTTP method used (e.g. `"GET"`), when the API has one.
    #[serde(default)]
    pub method: Option<String>,
    /// Total errors on this path.
    pub total: u64,
    /// Breakdown by individual status code, ordered by status. The API
    /// sends it as a map from status code to count.
    #[serde(default, deserialize_with = "status_counts")]
    pub by_status: Vec<NetworkErrorByStatus>,
}

/// Reads `{"502": 412}` into a list ordered by status, and also the list
/// shape this crate serializes to.
fn status_counts<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<NetworkErrorByStatus>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Wire {
        List(Vec<NetworkErrorByStatus>),
        Map(HashMap<String, u64>),
    }

    let mut counts = match Wire::deserialize(d)? {
        Wire::List(list) => return Ok(list),
        Wire::Map(map) => map
            .into_iter()
            .map(|(status, total)| {
                status
                    .parse()
                    .map(|status| NetworkErrorByStatus { status, total })
                    .map_err(|_| {
                        serde::de::Error::custom(format!(
                            "invalid status code `{status}`"
                        ))
                    })
            })
            .collect::<Result<Vec<_>, _>>()?,
    };
    counts.sort_by_key(|c| c.status);
    Ok(counts)
}

/// Edge-network error analytics for an application.
///
/// Returned by
/// [`AppResource::network_errors`](crate::resources::AppResource::network_errors).
///
/// Requires a Pro or Enterprise plan. Every field is empty when the window
/// has no data.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NetworkErrors {
    /// Aggregate totals for the analysis window.
    pub summary: NetworkErrorSummary,
    /// Error count per individual HTTP status code.
    pub by_status: Vec<NetworkErrorByStatus>,
    /// Time-bucketed error counts across the analysis window.
    pub timeseries: Vec<NetworkErrorTimeseries>,
    /// Most error-prone request paths.
    pub top_paths: Vec<NetworkErrorPath>,
    /// Error totals aggregated by HTTP method. Structure varies by API
    /// version; use [`Value`] for forward compatibility.
    pub by_method: Value,
}

/// Edge and origin latency percentiles in milliseconds.
///
/// Used in [`NetworkPerformanceSummary`] and
/// [`NetworkPerformanceTimeseries`]. The API sends fractional milliseconds,
/// rounded here, and no value for a window without requests, read as
/// `None`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct LatencyPercentiles {
    /// Median (50th percentile) latency in milliseconds.
    #[serde(default, deserialize_with = "super::lenient::millis")]
    pub p50: Option<u32>,
    /// 95th percentile latency in milliseconds.
    #[serde(default, deserialize_with = "super::lenient::millis")]
    pub p95: Option<u32>,
    /// 99th percentile latency in milliseconds.
    #[serde(default, deserialize_with = "super::lenient::millis")]
    pub p99: Option<u32>,
}

/// Aggregate latency summary for the analysis window.
///
/// Part of [`NetworkPerformance`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NetworkPerformanceSummary {
    /// Edge (CDN) latency percentiles.
    pub edge: LatencyPercentiles,
    /// Origin (application server) latency percentiles.
    pub origin: LatencyPercentiles,
    /// Total request count in the analysis window.
    pub requests: u64,
}

/// Latency data for a single time bucket.
///
/// Part of [`NetworkPerformance::timeseries`]. A `date` the API leaves out
/// reads as the Unix epoch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NetworkPerformanceTimeseries {
    /// The UTC timestamp that opens this time bucket.
    pub date: Timestamp,
    /// Number of requests in this bucket.
    pub requests: u64,
    /// Edge latency percentiles for this bucket.
    pub edge: LatencyPercentiles,
    /// Origin latency percentiles for this bucket.
    pub origin: LatencyPercentiles,
}

/// Per-country latency statistics.
///
/// Part of [`NetworkPerformance::countries`]. The `country_code` field
/// holds the ISO 3166-1 alpha-2 country code (JSON key `"type"`), empty if
/// the API leaves it out.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NetworkPerformanceCountry {
    /// ISO 3166-1 alpha-2 country code.
    #[serde(rename = "type")]
    pub country_code: String,
    /// Median latency for requests from this country in milliseconds.
    #[serde(default, deserialize_with = "super::lenient::millis")]
    pub p50: Option<u32>,
    /// 95th percentile latency in milliseconds.
    #[serde(default, deserialize_with = "super::lenient::millis")]
    pub p95: Option<u32>,
    /// Number of requests from this country.
    pub requests: u64,
}

/// Per-datacenter (colo) latency statistics.
///
/// Part of [`NetworkPerformance::colos`]. The `colo_id` field holds the
/// Cloudflare datacenter identifier (JSON key `"type"`), empty if the API
/// leaves it out.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NetworkPerformanceColo {
    /// Cloudflare datacenter identifier (e.g. `"GRU"`).
    #[serde(rename = "type")]
    pub colo_id: String,
    /// City where the datacenter is located, when known.
    pub city: Option<String>,
    /// Country where the datacenter is located, when known.
    pub country: Option<String>,
    /// Median latency for requests handled by this colo in milliseconds.
    #[serde(default, deserialize_with = "super::lenient::millis")]
    pub p50: Option<u32>,
    /// 95th percentile latency in milliseconds.
    #[serde(default, deserialize_with = "super::lenient::millis")]
    pub p95: Option<u32>,
    /// Number of requests handled by this colo.
    pub requests: u64,
}

/// Latency statistics for a single high-latency request path.
///
/// Part of [`NetworkPerformance::slowest_paths`]. A `path` the API leaves
/// out reads as an empty string.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NetworkPerformancePath {
    /// The request URI path.
    pub path: String,
    /// 95th percentile latency for this path in milliseconds.
    #[serde(default, deserialize_with = "super::lenient::millis")]
    pub p95: Option<u32>,
    /// 99th percentile latency for this path in milliseconds.
    #[serde(default, deserialize_with = "super::lenient::millis")]
    pub p99: Option<u32>,
    /// Total number of requests to this path.
    pub requests: u64,
}

/// Edge-network latency performance analytics for an application.
///
/// Returned by
/// [`AppResource::network_performance`](crate::resources::AppResource::network_performance).
///
/// Requires a Pro or Enterprise plan. Rate-limited to 10 requests per
/// 60 seconds per owner for cache misses. Every field is empty when the
/// window has no data.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NetworkPerformance {
    /// Aggregate latency summary for the analysis window.
    pub summary: NetworkPerformanceSummary,
    /// Time-bucketed latency data across the analysis window.
    pub timeseries: Vec<NetworkPerformanceTimeseries>,
    /// Per-country latency breakdown.
    pub countries: Vec<NetworkPerformanceCountry>,
    /// Per-datacenter latency breakdown.
    pub colos: Vec<NetworkPerformanceColo>,
    /// Highest-latency request paths.
    pub slowest_paths: Vec<NetworkPerformancePath>,
}

/// A single edge-network request log entry.
///
/// Returned as part of a [`Vec`] by
/// [`AppResource::network_logs`](crate::resources::AppResource::network_logs).
///
/// Requires a Pro or Enterprise plan. The API retains logs for a maximum of
/// 7 days. It sends each entry with the fields grouped under `client`,
/// `request` and `response`; the flat shape this struct serializes to is
/// accepted too.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "NetworkLogWire")]
#[non_exhaustive]
pub struct NetworkLogEntry {
    /// The UTC timestamp of the request.
    pub timestamp: Timestamp,
    /// The client's IP address, if available.
    pub ip: Option<String>,
    /// The client's ISO 3166-1 alpha-2 country code, if known.
    pub country: Option<String>,
    /// An approximate geographic location string, if known.
    pub location: Option<String>,
    /// The client's Autonomous System Number.
    pub asn: String,
    /// The `User-Agent` header value, if present.
    pub agent: Option<String>,
    /// Classification of the client (e.g. `"bot"` or `"human"`).
    pub category: Option<String>,
    /// Whether the request was blocked or altered by edge protection.
    pub mitigated: bool,
    /// The HTTP method (e.g. `"GET"`, `"POST"`).
    pub method: String,
    /// The `Host` header value.
    pub host: String,
    /// The request URI path.
    pub path: String,
    /// The raw query string, if present.
    pub query: Option<String>,
    /// The HTTP protocol version (e.g. `"HTTP/2"`).
    pub protocol: String,
    /// The `Referer` header value, if present.
    pub referer: Option<String>,
    /// The HTTP response status code.
    pub status: u16,
    /// The `Content-Type` of the response, if present.
    #[serde(rename = "contentType")]
    pub content_type: Option<String>,
    /// The edge cache result (e.g. `"HIT"` or `"MISS"`), if applicable.
    pub cache: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum NetworkLogWire {
    Nested {
        timestamp: Timestamp,
        client: NetworkLogClient,
        request: NetworkLogRequest,
        response: NetworkLogResponse,
    },
    Flat {
        timestamp: Timestamp,
        #[serde(flatten)]
        client: NetworkLogClient,
        #[serde(flatten)]
        request: NetworkLogRequest,
        #[serde(flatten)]
        response: NetworkLogResponse,
    },
}

#[derive(Deserialize)]
struct NetworkLogClient {
    ip: Option<String>,
    country: Option<String>,
    location: Option<String>,
    asn: String,
    agent: Option<String>,
    category: Option<String>,
}

#[derive(Deserialize)]
struct NetworkLogRequest {
    mitigated: bool,
    method: String,
    host: String,
    path: String,
    query: Option<String>,
    protocol: String,
    referer: Option<String>,
}

#[derive(Deserialize)]
struct NetworkLogResponse {
    status: u16,
    #[serde(rename = "contentType")]
    content_type: Option<String>,
    cache: Option<String>,
}

impl From<NetworkLogWire> for NetworkLogEntry {
    fn from(wire: NetworkLogWire) -> Self {
        let (NetworkLogWire::Nested {
            timestamp,
            client,
            request,
            response,
        }
        | NetworkLogWire::Flat {
            timestamp,
            client,
            request,
            response,
        }) = wire;
        Self {
            timestamp,
            ip: client.ip,
            country: client.country,
            location: client.location,
            asn: client.asn,
            agent: client.agent,
            category: client.category,
            mitigated: request.mitigated,
            method: request.method,
            host: request.host,
            path: request.path,
            query: request.query,
            protocol: request.protocol,
            referer: request.referer,
            status: response.status,
            content_type: response.content_type,
            cache: response.cache,
        }
    }
}

/// One custom domain and the applications serving it.
///
/// Part of [`LoadBalancers`]. A group with two or more applications is an
/// active load balancer: traffic is balanced across them at the edge,
/// with automatic failover when an application is offline.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoadBalancer {
    /// The custom domain.
    pub hostname: String,
    /// Applications serving this domain.
    pub apps: Vec<LoadBalancerApp>,
}

/// One application inside a [`LoadBalancer`] group.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoadBalancerApp {
    /// The application's unique identifier.
    pub id: String,
    /// The application's name.
    pub name: String,
    /// The cluster currently hosting the application.
    pub cluster: Option<String>,
}

/// The account's custom domains grouped by hostname.
///
/// Returned by [`Client::load_balancers`](crate::Client::load_balancers).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoadBalancers {
    /// Maximum applications allowed on one domain for the account's plan:
    /// 2 on Standard, 5 on Pro, 10 on Enterprise.
    pub limit: u8,
    /// Custom domains grouped by hostname. Empty when no application has
    /// a custom domain attached.
    pub balancers: Vec<LoadBalancer>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::NetworkErrors;

    #[test]
    fn network_errors_round_trip_through_the_crates_own_shape() {
        let errors: NetworkErrors = serde_json::from_value(json!({
            "top_paths": [{
                "path": "/",
                "method": "GET",
                "total": 3,
                "by_status": { "504": 1, "502": 2 }
            }]
        }))
        .unwrap();
        let again: NetworkErrors =
            serde_json::from_value(serde_json::to_value(&errors).unwrap())
                .unwrap();
        let counts: Vec<_> = again.top_paths[0]
            .by_status
            .iter()
            .map(|c| (c.status, c.total))
            .collect();
        assert_eq!(counts, [(502, 2), (504, 1)]);
    }
}

/// An application's outbound connections over the last 15 minutes, as
/// Square Shield saw them on the node.
///
/// Returned by
/// [`AppResource::network_outbound`](crate::resources::AppResource::network_outbound).
/// It is the other direction of the network logs, which show the requests
/// that reach the application.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OutboundConnections {
    /// The period the figures cover.
    pub window: OutboundWindow,
    /// One row per hostname, up to 64; the rest is counted in `other`.
    /// Empty while the application is stopped.
    pub hosts: Vec<OutboundHost>,
    /// The hostnames past the first 64, summed.
    pub other: OutboundOther,
    /// New connections per minute over the window.
    pub connections_per_minute: Vec<ConnectionsPerMinute>,
}

/// The period an [`OutboundConnections`] covers. Either end is `None` when
/// nothing was captured.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OutboundWindow {
    /// Start of the window.
    pub from: Option<Timestamp>,
    /// End of the window.
    pub to: Option<Timestamp>,
}

/// The connections an application opened to one hostname.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OutboundHost {
    /// The hostname, or the bare IP when `source` is [`OutboundSource::Ip`].
    pub host: String,
    /// A platform Square Shield knows, such as `"discord"`.
    pub platform: Option<String>,
    /// Where the hostname came from.
    pub source: Option<OutboundSource>,
    /// The transport protocol.
    pub protocol: Option<OutboundProtocol>,
    /// New connections in the window.
    pub connections: u64,
    /// Estimated requests per second. `None` outside the destinations
    /// Square Shield watches.
    pub requests_per_second: Option<f64>,
    /// Bytes sent. `None` outside the destinations Square Shield watches.
    pub bytes_out: Option<u64>,
    /// The first connection in the window.
    pub first_seen: Option<Timestamp>,
    /// The last connection in the window.
    pub last_seen: Option<Timestamp>,
    /// Up to 3 destinations, as `ip:port`. Behind a `squareweb.app` or
    /// `squarecloud.app` name an IPv4 address shows only its first and
    /// last octets.
    pub destinations: Vec<String>,
    /// Whether the counts are approximate.
    pub approx: bool,
}

/// Where the hostname of an [`OutboundHost`] came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum OutboundSource {
    /// The TLS client hello (SNI).
    Sni,
    /// The QUIC client hello.
    Quic,
    /// An encrypted client hello (ECH).
    Ech,
    /// A DNS lookup.
    Dns,
    /// No name was seen; the host is the IP.
    Ip,
    /// A source this client does not recognise yet.
    #[serde(other)]
    Unknown,
}

/// The transport of an [`OutboundHost`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum OutboundProtocol {
    /// TCP.
    Tcp,
    /// QUIC.
    Quic,
    /// A protocol this client does not recognise yet.
    #[serde(other)]
    Unknown,
}

/// The hostnames of an [`OutboundConnections`] past the first 64.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OutboundOther {
    /// How many hostnames were left out.
    pub hosts: u64,
    /// Their new connections in the window.
    pub connections: u64,
}

/// New outbound connections in one minute.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectionsPerMinute {
    /// The minute.
    pub at: Timestamp,
    /// New connections in it.
    pub count: u64,
}

/// What [`AppResource::attach_custom_domain`] did.
///
/// [`AppResource::attach_custom_domain`]: crate::resources::AppResource::attach_custom_domain
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomDomainAttach {
    /// The domain is attached to the application.
    Attached,
    /// The account uses the domain for the first time: create this DNS
    /// record, then call again to attach it.
    VerificationRequired(DomainVerification),
}

/// The DNS record proving an account holds a custom domain. It is always
/// the same for the same account and domain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DomainVerification {
    /// The record type, `"txt"`.
    #[serde(rename = "type")]
    pub record_type: String,
    /// The record name, such as `_squarecloud-verify.example.com`.
    pub name: String,
    /// The value to store in the record.
    pub value: String,
}
