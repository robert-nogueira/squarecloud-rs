use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes of `GET /apps/{app_id}/network/dns`, returned by
/// [`AppResource::dns_records`](crate::resources::AppResource::dns_records).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppNetworkDnsError {
    /// The application does not have a custom domain attached.
    NoCustomDomain,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppNetworkDnsError,
    [
        "NO_CUSTOM_DOMAIN",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/{app_id}/network/analytics`, returned by
/// [`AppResource::analytics`](crate::resources::AppResource::analytics) and
/// [`AppResource::analytics_filtered`](crate::resources::AppResource::analytics_filtered).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppNetworkAnalyticsError {
    /// `start`/`end` are missing, malformed, or invert the time range.
    InvalidTimeRange,
    /// A drill-down filter does not match its expected format.
    InvalidFilter,
    /// Failed to fetch analytics from the edge provider.
    UnableToFetchAnalytics,
    /// Edge analytics are busy and no cached data covers the window;
    /// retry shortly.
    AnalyticsBusy,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppNetworkAnalyticsError,
    [
        "INVALID_TIME_RANGE",
        "INVALID_FILTER",
        "UNABLE_TO_FETCH_ANALYTICS",
        "ANALYTICS_BUSY",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `POST /apps/{app_id}/network/custom`, returned by
/// [`AppResource::set_custom_domain`](crate::resources::AppResource::set_custom_domain)
/// and
/// [`AppResource::attach_custom_domain`](crate::resources::AppResource::attach_custom_domain).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostAppNetworkCustomError {
    /// The domain is not a valid fully qualified domain name.
    InvalidDomain,
    /// Square Cloud domains cannot be used as a custom domain.
    ReservedDomain,
    /// The domain is already attached to an application owned by another
    /// account.
    DomainAlreadyExists,
    /// The domain attachment failed at the edge provider.
    DnsFailed,
    /// The plan's limit of applications on this domain was reached.
    LoadBalancerLimitReached,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The endpoint requires a higher plan than the account currently has.
    UpgradeRequired,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The request payload exceeds the accepted size.
    PayloadTooLarge,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// The application has no subdomain, so it isn't a website and can't
    /// have a custom domain.
    NotAWebsite,
    /// The account uses this custom domain for the first time and its TXT
    /// verification record was not found.
    /// [`AppResource::attach_custom_domain`](crate::resources::AppResource::attach_custom_domain)
    /// returns that record to create.
    DomainNotVerified,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostAppNetworkCustomError,
    [
        "INVALID_DOMAIN",
        "RESERVED_DOMAIN",
        "DOMAIN_ALREADY_EXISTS",
        "DNS_FAILED",
        "LOAD_BALANCER_LIMIT_REACHED",
        "KEEP_CALM",
        "UPGRADE_REQUIRED",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PAYLOAD_TOO_LARGE",
        "PERMISSION_DENIED",
        "NOT_A_WEBSITE",
        "DOMAIN_NOT_VERIFIED",
    ]
);

/// Error codes of `POST /apps/{app_id}/network/purge_cache`, returned by
/// [`AppResource::purge_cache`](crate::resources::AppResource::purge_cache).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PostAppNetworkPurgeCacheError {
    /// The cache purge failed at the edge provider.
    PurgeCacheFailed,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// The application has no domain (a bot or worker), so there is no
    /// edge cache to purge.
    NoDomain,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    PostAppNetworkPurgeCacheError,
    [
        "PURGE_CACHE_FAILED",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
        "NO_DOMAIN",
    ]
);

/// Error codes of `GET /apps/{app_id}/network/outbound`, returned by
/// [`AppResource::network_outbound`](crate::resources::AppResource::network_outbound).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppNetworkOutboundError {
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// The outbound capture is off on the application's node.
    OutboundUnavailable,
    /// The outbound connections could not be read. Try again later.
    OutboundFailed,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppNetworkOutboundError,
    [
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
        "OUTBOUND_UNAVAILABLE",
        "OUTBOUND_FAILED",
    ]
);

/// Error codes of `GET /apps/{app_id}/network/logs`, returned by
/// [`AppResource::network_logs`](crate::resources::AppResource::network_logs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppNetworkLogsError {
    /// `start`/`end` are missing, malformed, or invert the time range.
    InvalidTimeRange,
    /// Failed to fetch analytics from the edge provider.
    UnableToFetchAnalytics,
    /// Edge analytics are busy and no cached data covers the window;
    /// retry shortly.
    AnalyticsBusy,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The endpoint requires a higher plan than the account currently has.
    UpgradeRequired,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppNetworkLogsError,
    [
        "INVALID_TIME_RANGE",
        "UNABLE_TO_FETCH_ANALYTICS",
        "ANALYTICS_BUSY",
        "KEEP_CALM",
        "UPGRADE_REQUIRED",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/{app_id}/network/errors`, returned by
/// [`AppResource::network_errors`](crate::resources::AppResource::network_errors).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppNetworkErrorsError {
    /// `start`/`end` are missing, malformed, or invert the time range.
    InvalidTimeRange,
    /// Failed to fetch error data from the edge provider.
    UnableToFetchErrors,
    /// Edge analytics are busy and no cached data covers the window;
    /// retry shortly.
    AnalyticsBusy,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppNetworkErrorsError,
    [
        "INVALID_TIME_RANGE",
        "UNABLE_TO_FETCH_ERRORS",
        "ANALYTICS_BUSY",
        "KEEP_CALM",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
    ]
);

/// Error codes of `GET /apps/{app_id}/network/performance`, returned by
/// [`AppResource::network_performance`](crate::resources::AppResource::network_performance).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum GetAppNetworkPerformanceError {
    /// `start`/`end` are missing, malformed, or invert the time range.
    InvalidTimeRange,
    /// Failed to fetch performance data from the edge provider.
    UnableToFetchPerformance,
    /// Edge analytics are busy and no cached data covers the window;
    /// retry shortly.
    AnalyticsBusy,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The endpoint requires a higher plan than the account currently has.
    UpgradeRequired,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The account or API key request limit was reached, or the IP is
    /// temporarily blocked after repeated invalid keys.
    RateLimited,
    /// The API key lacks the scope this route requires.
    MissingScope,
    /// The API key is restricted to resources that do not cover this
    /// request.
    ResourceNotAllowed,
    /// The caller is a workspace member without two-factor
    /// authentication, in a workspace that requires it.
    TwoFactorRequired,
    /// SquareCloud's own backing service is briefly unavailable (not a
    /// user database); retry in a few seconds.
    DatabaseUnavailable,
    /// The `Authorization` header is missing, malformed, or the
    /// credentials are not valid.
    AccessDenied,
    /// Unexpected internal failure. Try again later.
    InternalServerError,
    /// The caller lacks permission for this operation (workspace role
    /// or restricted resource).
    PermissionDenied,
    /// A code returned by the API that this client does not recognise.
    /// The inner [`ErrorCode`] preserves the raw wire string.
    #[serde(untagged)]
    Unknown(ErrorCode),
}

impl_service_error_code!(
    GetAppNetworkPerformanceError,
    [
        "INVALID_TIME_RANGE",
        "UNABLE_TO_FETCH_PERFORMANCE",
        "ANALYTICS_BUSY",
        "KEEP_CALM",
        "UPGRADE_REQUIRED",
        "APP_NOT_FOUND",
        "RATE_LIMITED",
        "MISSING_SCOPE",
        "RESOURCE_NOT_ALLOWED",
        "TWO_FACTOR_REQUIRED",
        "DATABASE_UNAVAILABLE",
        "ACCESS_DENIED",
        "INTERNAL_SERVER_ERROR",
        "PERMISSION_DENIED",
    ]
);
