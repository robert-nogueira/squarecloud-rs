use jiff::Timestamp;
use serde::Deserialize;

use crate::{
    http::{
        endpoints::apps::network::{
            GetAppNetworkAnalytics, GetAppNetworkDns, GetAppNetworkErrors,
            GetAppNetworkLogs, GetAppNetworkOutbound,
            GetAppNetworkPerformance, PostAppNetworkCustom,
            PostAppNetworkPurgeCache,
        },
        errors::{
            ApiError, GetAppNetworkAnalyticsError, GetAppNetworkDnsError,
            GetAppNetworkErrorsError, GetAppNetworkLogsError,
            GetAppNetworkOutboundError, GetAppNetworkPerformanceError,
            PostAppNetworkCustomError, PostAppNetworkPurgeCacheError,
            ServiceErrorCode,
        },
        read_reply,
    },
    types::{
        Analytics, AnalyticsFilters, CustomDomainAttach, DnsRecord,
        DomainVerification, NetworkErrors, NetworkLogEntry,
        NetworkPerformance, OutboundConnections,
    },
};

use super::AppResource;

/// The query form of a window bound: RFC 3339 in UTC, fraction dropped.
fn query_time(at: Timestamp) -> String {
    format!("{at:.0}")
}

impl AppResource {
    /// Returns edge-network analytics for the application over a time window.
    ///
    /// The maximum retention window is 7 days. Returns an [`Analytics`] with
    /// empty vectors when the requested window precedes the application's
    /// creation date.
    ///
    /// `start` and `end` take a [`Timestamp`] or a
    /// [`jiff::ZonedDateTime`]; they are sent in UTC, in whole seconds.
    /// The crate's own `jiff` has no time-zone data, so a window in a
    /// local or named zone needs a `jiff` dependency with its default
    /// features.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn analytics(
        &self,
        start: impl Into<Timestamp>,
        end: impl Into<Timestamp>,
    ) -> Result<Analytics, ApiError<GetAppNetworkAnalyticsError>> {
        self.analytics_filtered(start, end, AnalyticsFilters::default())
            .await
    }

    /// Returns edge-network analytics restricted by drill-down filters.
    ///
    /// Every filter set on [`AnalyticsFilters`] is applied to all
    /// breakdowns at once (e.g. filtering by country restricts the paths,
    /// browsers and IPs tables to that country's traffic).
    ///
    /// `start` and `end` are read as in [`analytics`](Self::analytics).
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Service`] with
    /// [`GetAppNetworkAnalyticsError::InvalidFilter`] if a filter value does
    /// not match its expected format, or [`ApiError::Transport`] if the
    /// request fails or the reply does not decode.
    pub async fn analytics_filtered(
        &self,
        start: impl Into<Timestamp>,
        end: impl Into<Timestamp>,
        filters: AnalyticsFilters,
    ) -> Result<Analytics, ApiError<GetAppNetworkAnalyticsError>> {
        self.client
            .send(GetAppNetworkAnalytics {
                app_id: &self.id,
                start: query_time(start.into()),
                end: query_time(end.into()),
                filters: &filters,
            })
            .await
    }

    /// Returns the DNS records the caller must configure at their domain
    /// registrar so the edge provider can validate ownership and issue
    /// SSL for the attached custom domain.
    ///
    /// Typically one or two ownership-validation `txt` records plus the
    /// routing `cname` record pointing at `cname.squareweb.app`. Returns
    /// an empty `Vec` when the custom hostname is not registered on the
    /// edge yet. Each record's `status` reflects the edge provider's
    /// validation state (e.g. `"pending"`, `"pending_validation"`,
    /// `"active"`). Cached for 30 seconds per (owner, application).
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn dns_records(
        &self,
    ) -> Result<Vec<DnsRecord>, ApiError<GetAppNetworkDnsError>> {
        self.client
            .send(GetAppNetworkDns { app_id: &self.id })
            .await
    }

    /// Associates a custom domain with the application.
    ///
    /// `custom` must be a fully-qualified domain name that the caller has
    /// pointed at the records returned by
    /// [`dns_records`](AppResource::dns_records). Returns `Ok(true)` when the
    /// domain is registered.
    ///
    /// The first time the account uses a domain the API answers
    /// [`PostAppNetworkCustomError::DomainNotVerified`] with a DNS record to
    /// create; [`attach_custom_domain`](Self::attach_custom_domain) returns
    /// that record.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Service`] with
    /// [`PostAppNetworkCustomError::InvalidDomain`] if the domain is malformed
    /// or already in use, or [`ApiError::Transport`] if the request fails or
    /// the reply does not decode.
    pub async fn set_custom_domain(
        &self,
        custom: &str,
    ) -> Result<bool, ApiError<PostAppNetworkCustomError>> {
        self.client
            .send(PostAppNetworkCustom {
                app_id: &self.id,
                custom,
            })
            .await
            .map(|_| true)
    }

    /// Attaches the custom domain `custom` to the application, or returns
    /// the DNS record that proves the account holds it.
    ///
    /// The first time the account uses a domain the answer is
    /// [`CustomDomainAttach::VerificationRequired`]: create the TXT record
    /// at the DNS provider, then call again, and the same call attaches the
    /// domain once the record is found. The record is not asked while
    /// another application of the account already uses the domain.
    ///
    /// Needs a Standard, Pro or Enterprise plan and a website (an
    /// application with a subdomain). To remove the custom domain use
    /// [`set_custom_domain`](Self::set_custom_domain) with `"@"`.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error, such as
    /// [`PostAppNetworkCustomError::InvalidDomain`] or
    /// [`PostAppNetworkCustomError::UpgradeRequired`].
    pub async fn attach_custom_domain(
        &self,
        custom: &str,
    ) -> Result<CustomDomainAttach, ApiError<PostAppNetworkCustomError>> {
        #[derive(Deserialize)]
        #[serde(tag = "status", rename_all = "lowercase")]
        enum Reply {
            Success {},
            // `record` is read on its own, so a record of an unexpected
            // shape still leaves the code.
            Error {
                code: String,
                #[serde(default)]
                record: Option<serde_json::Value>,
            },
        }
        let response = self
            .client
            .execute(PostAppNetworkCustom {
                app_id: &self.id,
                custom,
            })
            .await?;
        let reply =
            read_reply(response, |reply| matches!(reply, Reply::Error { .. }))
                .await?;
        match reply {
            Reply::Success {} => Ok(CustomDomainAttach::Attached),
            Reply::Error { code, record } => {
                let record = record.and_then(|value| {
                    serde_json::from_value::<DomainVerification>(value).ok()
                });
                match (PostAppNetworkCustomError::from_wire(code), record) {
                    (
                        PostAppNetworkCustomError::DomainNotVerified,
                        Some(record),
                    ) => Ok(CustomDomainAttach::VerificationRequired(record)),
                    (code, _) => Err(ApiError::Service { code }),
                }
            }
        }
    }

    /// Returns edge-network error analytics for the application.
    ///
    /// The [`NetworkErrors`] value includes aggregate totals, a per-status
    /// breakdown, time-bucketed timeseries data, and the most error-prone
    /// paths. Set `include_4xx` to `true` to include 4xx client errors in
    /// the response (default: 5xx only).
    ///
    /// Requires a Pro or Enterprise plan.
    ///
    /// `start` and `end` are read as in [`analytics`](Self::analytics).
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn network_errors(
        &self,
        include_4xx: bool,
        start: impl Into<Timestamp>,
        end: impl Into<Timestamp>,
    ) -> Result<NetworkErrors, ApiError<GetAppNetworkErrorsError>> {
        self.client
            .send(GetAppNetworkErrors {
                app_id: &self.id,
                start: query_time(start.into()),
                end: query_time(end.into()),
                include_4xx,
            })
            .await
    }

    /// Returns edge-network request logs for the application.
    ///
    /// Each [`NetworkLogEntry`] contains the timestamp, client information,
    /// request details, and response metadata for a single edge request.
    ///
    /// The API retains logs for a maximum of 7 days.
    ///
    /// `start` and `end` are read as in [`analytics`](Self::analytics).
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn network_logs(
        &self,
        start: impl Into<Timestamp>,
        end: impl Into<Timestamp>,
    ) -> Result<Vec<NetworkLogEntry>, ApiError<GetAppNetworkLogsError>> {
        self.client
            .send(GetAppNetworkLogs {
                app_id: &self.id,
                start: query_time(start.into()),
                end: query_time(end.into()),
            })
            .await
    }

    /// Returns who the application connected to in the last 15 minutes, one
    /// row per hostname: the other direction of
    /// [`network_logs`](Self::network_logs).
    ///
    /// A stopped application answers an empty `hosts`.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with
    /// [`GetAppNetworkOutboundError::OutboundUnavailable`] when the capture is
    /// off on the application's node.
    pub async fn network_outbound(
        &self,
    ) -> Result<OutboundConnections, ApiError<GetAppNetworkOutboundError>>
    {
        self.client
            .send(GetAppNetworkOutbound { app_id: &self.id })
            .await
    }

    /// Returns edge-network latency performance analytics for the application.
    ///
    /// The [`NetworkPerformance`] value includes aggregate latency
    /// percentiles (p50/p95/p99), time-bucketed timeseries, and breakdowns
    /// by country, datacenter, and the slowest request paths.
    ///
    /// Maximum window is 7 days.
    ///
    /// `start` and `end` are read as in [`analytics`](Self::analytics).
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn network_performance(
        &self,
        start: impl Into<Timestamp>,
        end: impl Into<Timestamp>,
    ) -> Result<NetworkPerformance, ApiError<GetAppNetworkPerformanceError>>
    {
        self.client
            .send(GetAppNetworkPerformance {
                app_id: &self.id,
                start: query_time(start.into()),
                end: query_time(end.into()),
            })
            .await
    }

    /// Purges the edge cache for the application.
    ///
    /// Returns `Ok(true)` when the purge has been queued.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn purge_cache(
        &self,
    ) -> Result<bool, ApiError<PostAppNetworkPurgeCacheError>> {
        self.client
            .send(PostAppNetworkPurgeCache { app_id: &self.id })
            .await
            .map(|_| true)
    }
}
