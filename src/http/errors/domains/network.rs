use serde::{Deserialize, Serialize};

use crate::http::errors::ErrorCode;

/// Error codes returned by network operations (analytics, DNS, custom
/// domain, logs, performance, cache purge).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum NetworkErrorCode {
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
    /// The application does not have a custom domain attached.
    NoCustomDomain,
    /// `start`/`end` are missing, malformed, or invert the time range.
    InvalidTimeRange,
    /// A drill-down filter does not match its expected format.
    InvalidFilter,
    /// Failed to fetch analytics from the edge provider.
    UnableToFetchAnalytics,
    /// Failed to fetch error data from the edge provider.
    UnableToFetchErrors,
    /// Failed to fetch performance data from the edge provider.
    UnableToFetchPerformance,
    /// Edge analytics are busy and no cached data covers the window;
    /// retry shortly.
    AnalyticsBusy,
    /// The cache purge failed at the edge provider.
    PurgeCacheFailed,
    /// Short-lived rate limit; retry after a few seconds.
    KeepCalm,
    /// The endpoint requires a higher plan than the account currently has.
    UpgradeRequired,
    /// The application does not exist or is not owned by the caller.
    AppNotFound,
    /// The API token in the `Authorization` header is invalid or revoked.
    InvalidAccessToken,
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
    /// The application has no domain (a bot or worker), so there is no
    /// edge cache to purge.
    NoDomain,
    /// The application has no subdomain, so it isn't a website and can't
    /// have a custom domain.
    NotAWebsite,
    /// The outbound capture is off on the application's node.
    OutboundUnavailable,
    /// The outbound connections could not be read. Try again later.
    OutboundFailed,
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

impl_service_error_code!(NetworkErrorCode);
