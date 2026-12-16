use jiff::Timestamp;
use serde_json::json;

use crate::{
    Endpoint,
    http::{
        NoData,
        errors::{ApiError, NetworkErrorCode},
    },
    types::{
        Analytics, AnalyticsFilters, DnsRecord, NetworkErrors,
        NetworkLogEntry, NetworkPerformance, OutboundConnections,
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
    ) -> Result<Analytics, ApiError<NetworkErrorCode>> {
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
    /// Returns [`ApiError::Service`] with [`NetworkErrorCode::InvalidFilter`]
    /// if a filter value does not match its expected format, or
    /// [`ApiError::Transport`] if the request fails or the reply does not
    /// decode.
    pub async fn analytics_filtered(
        &self,
        start: impl Into<Timestamp>,
        end: impl Into<Timestamp>,
        filters: AnalyticsFilters,
    ) -> Result<Analytics, ApiError<NetworkErrorCode>> {
        self.client
            .request_endpoint(Endpoint::get_app_analytics(
                &self.id,
                &query_time(start.into()),
                &query_time(end.into()),
                &filters,
            ))
            .await?
            .into_result_t()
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
    ) -> Result<Vec<DnsRecord>, ApiError<NetworkErrorCode>> {
        self.client
            .request_endpoint(Endpoint::get_app_dns_records(&self.id))
            .await?
            .into_result_t()
    }

    /// Associates a custom domain with the application.
    ///
    /// `custom` must be a fully-qualified domain name that the caller has
    /// pointed at the records returned by
    /// [`dns_records`](AppResource::dns_records). Returns `Ok(true)` when the
    /// domain is registered.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Service`] with [`NetworkErrorCode::InvalidDomain`]
    /// if the domain is malformed or already in use, or
    /// [`ApiError::Transport`] if the request fails or the reply does not
    /// decode.
    pub async fn set_custom_domain(
        &self,
        custom: &str,
    ) -> Result<bool, ApiError<NetworkErrorCode>> {
        let endpoint = Endpoint::set_app_custom_domain(&self.id);
        let request = endpoint
            .request_builder(&self.client.http_client, &self.client.base_url)
            .json(&json!({"custom": custom}))
            .build()?;
        self.client
            .execute_request::<NoData>(request)
            .await?
            .into_bool_result()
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
    ) -> Result<NetworkErrors, ApiError<NetworkErrorCode>> {
        self.client
            .request_endpoint(Endpoint::network_errors(
                &self.id,
                include_4xx,
                &query_time(start.into()),
                &query_time(end.into()),
            ))
            .await?
            .into_result_t()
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
    ) -> Result<Vec<NetworkLogEntry>, ApiError<NetworkErrorCode>> {
        self.client
            .request_endpoint(Endpoint::network_logs(
                &self.id,
                &query_time(start.into()),
                &query_time(end.into()),
            ))
            .await?
            .into_result_t()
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
    /// [`NetworkErrorCode::OutboundUnavailable`] when the capture is off on
    /// the application's node.
    pub async fn network_outbound(
        &self,
    ) -> Result<OutboundConnections, ApiError<NetworkErrorCode>> {
        self.client
            .request_endpoint(Endpoint::network_outbound(&self.id))
            .await?
            .into_result_t()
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
    ) -> Result<NetworkPerformance, ApiError<NetworkErrorCode>> {
        self.client
            .request_endpoint(Endpoint::network_performance(
                &self.id,
                &query_time(start.into()),
                &query_time(end.into()),
            ))
            .await?
            .into_result_t()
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
    ) -> Result<bool, ApiError<NetworkErrorCode>> {
        self.client
            .request_endpoint::<NoData>(Endpoint::purge_edge_cache(&self.id))
            .await?
            .into_bool_result()
    }
}
