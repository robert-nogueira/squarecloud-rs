//! Error types returned by API operations.
//!
//! Every API method returns [`ApiError<C>`], where `C` is the error code
//! enum of the route it calls, named after the route ([`GetAppEnvsError`]
//! for `GET /apps/{app_id}/envs`, [`PostObjectsError`] for a Blob upload).
//! Each enum lists the codes its route is documented to answer; a code it
//! does not recognise is preserved in its `Unknown` variant as a raw
//! [`ErrorCode`]. A method that calls several routes returns an enum of
//! its own with their codes combined, such as [`UploadLargeError`].
//!
//! [`BlobItemError`] and [`RestoreFailure`] are the codes that come inside
//! a reply that succeeded, for one object or for a finished restore.

/// Implements the sealed [`ServiceErrorCode`] machinery plus the
/// `enum == ErrorCode` comparison for an error-code enum, which also
/// lists the wire codes of its variants for the tests to compare with the
/// spec.
macro_rules! impl_service_error_code {
    ($ty:ty, [$($code:literal),* $(,)?]) => {
        impl crate::http::errors::sealed::Sealed for $ty {}
        impl crate::http::errors::ServiceErrorCode for $ty {
            const NAME: &'static str = stringify!($ty);
            const CODES: &'static [&'static str] = &[$($code),*];
            fn is_unknown(&self) -> bool {
                matches!(self, Self::Unknown(_))
            }
        }
        impl PartialEq<crate::http::errors::ErrorCode> for $ty {
            fn eq(&self, other: &crate::http::errors::ErrorCode) -> bool {
                other == self
            }
        }
    };
}

mod code;
mod results;
mod routes;

pub use code::ErrorCode;
pub use results::{BlobItemError, RestoreFailure};
pub use routes::{
    DeleteAppDeployGithubAppError, DeleteAppEnvsError, DeleteAppError,
    DeleteAppFileError, DeleteDatabaseError, DeleteObjectsChunkedError,
    DeleteObjectsError, DeleteSharesError, DeleteWorkspaceApplicationsError,
    DeleteWorkspaceDatabasesError, DeleteWorkspaceMembersError,
    DeleteWorkspacesError, DeleteWorkspacesLeaveError,
    GetAccountSettingsError, GetAccountStatsError,
    GetAppCurrentDeploymentError, GetAppDeploymentsError, GetAppEnvsError,
    GetAppError, GetAppFileContentError, GetAppFilesError, GetAppLogsError,
    GetAppMetricsError, GetAppNetworkAnalyticsError, GetAppNetworkDnsError,
    GetAppNetworkErrorsError, GetAppNetworkLogsError,
    GetAppNetworkOutboundError, GetAppNetworkPerformanceError,
    GetAppRealtimeError, GetAppSnapshotsError, GetAppSnapshotsRestoreError,
    GetAppStatusError, GetAppsDomainsError, GetAppsLoadBalancersError,
    GetAppsStatusError, GetDatabaseCertificateError, GetDatabaseError,
    GetDatabaseMetricsError, GetDatabaseSnapshotsError,
    GetDatabaseSnapshotsRestoreError, GetDatabaseStatusError,
    GetDatabasesStatusError, GetObjectsChunkedError,
    GetObjectsChunkedOpenError, GetObjectsDownloadError, GetObjectsError,
    GetObjectsInfoError, GetS3CredentialsError, GetServiceStatusError,
    GetSharesError, GetUsersMeError, GetUsersSnapshotsError,
    GetWorkspaceError, GetWorkspaceMembersCodeError, GetWorkspacesError,
    PatchAppFileError, PatchDatabaseError, PatchObjectsChunkedError,
    PatchObjectsError, PatchWorkspaceMembersError, PatchWorkspacesError,
    PostAppCommitError, PostAppDeployGithubAppError,
    PostAppDeployWebhookError, PostAppEnvsError, PostAppNetworkCustomError,
    PostAppNetworkPurgeCacheError, PostAppRestartError, PostAppSnapshotsError,
    PostAppSnapshotsRestoreError, PostAppStartError, PostAppStopError,
    PostAppsError, PostDatabaseCredentialsResetError,
    PostDatabaseSnapshotsError, PostDatabaseSnapshotsRestoreError,
    PostDatabaseStartError, PostDatabaseStopError, PostDatabasesError,
    PostObjectsChunkedError, PostObjectsCopyError, PostObjectsError,
    PostSharesError, PostUploadTokensError, PostWorkspaceApplicationsError,
    PostWorkspaceDatabasesError, PostWorkspaceMembersError,
    PostWorkspacesError, PutAccountSettingsError, PutAppEnvsError,
    PutAppFileError, PutObjectsChunkedError, RedefineCredentialError,
    UploadLargeError,
};

mod sealed {
    pub trait Sealed {}
}

/// Implemented by every error code enum of this module.
///
/// This trait is sealed: it cannot be implemented outside this crate.
/// [`ErrorCode`] deliberately does **not** implement it: that exclusion
/// is what allows the crate to provide a blanket conversion from any
/// route's [`ApiError`] into `ApiError<ErrorCode>` without
/// overlapping the standard library's identity `From` impl. Treat the
/// absence of that impl as a semver commitment.
pub trait ServiceErrorCode:
    sealed::Sealed
    + std::fmt::Debug
    + Clone
    + PartialEq
    + Eq
    + serde::Serialize
    + serde::de::DeserializeOwned
{
    /// The enum's name, for contract test reports.
    #[doc(hidden)]
    const NAME: &'static str;

    /// The wire codes of the enum's variants, `Unknown` aside.
    #[doc(hidden)]
    const CODES: &'static [&'static str];

    /// Parses a raw wire code (e.g. `"APP_NOT_FOUND"`) into this enum.
    ///
    /// Codes this enum does not recognise land in its `Unknown` variant
    /// with the raw string preserved.
    fn from_wire(code: String) -> Self {
        serde_json::from_value(serde_json::Value::String(code))
            .expect("error-code enums accept any string via Unknown fallback")
    }

    /// Returns this code's raw wire string as a type-erased [`ErrorCode`].
    fn erase(&self) -> ErrorCode {
        match serde_json::to_value(self)
            .expect("error codes serialize to JSON strings")
        {
            serde_json::Value::String(s) => ErrorCode(s),
            other => unreachable!("error code serialized as {other:?}"),
        }
    }

    /// Returns `true` when this value is the enum's `Unknown` fallback,
    /// i.e. the API sent a code this catalogue does not recognise.
    fn is_unknown(&self) -> bool;

    /// See [`ErrorCode::is_rate_limited`].
    fn is_rate_limited(&self) -> bool {
        self.erase().is_rate_limited()
    }

    /// See [`ErrorCode::is_retryable`].
    fn is_retryable(&self) -> bool {
        self.erase().is_retryable()
    }
}

/// Returns `true` when `code` parses into a catalogued (non-`Unknown`)
/// variant of `C`. Not part of the public API.
///
/// Used by contract tests to verify that every error code documented in
/// the OpenAPI spec is catalogued in the error-code enum of the route
/// that returns it.
#[doc(hidden)]
pub fn code_is_known<C: ServiceErrorCode>(code: &str) -> bool {
    !C::from_wire(code.to_owned()).is_unknown()
}

/// An error returned by any API operation.
///
/// Most methods on [`Client`](crate::Client) and on resource handles
/// return `Result<_, ApiError<C>>`, where `C` is the error code enum of
/// the route they call (e.g. [`GetAppEnvsError`] for
/// [`list_envs`](crate::resources::AppResource::list_envs)). Match on this
/// enum to distinguish
/// between a transport-level failure and a structured error from the
/// SquareCloud API.
///
/// New variants may be added in a minor release, so a `match` on it needs
/// a wildcard arm.
///
/// The default type parameter is the type-erased [`ErrorCode`], so code
/// that composes calls to several routes can propagate everything as plain
/// `ApiError` via `?` (see the `From` conversion).
#[derive(Debug)]
#[non_exhaustive]
pub enum ApiError<C = ErrorCode> {
    /// The request did not produce a usable API response: it could not be
    /// built, the network failed, or the reply did not decode into the
    /// expected shape. Inspect the inner error (`is_connect`, `is_decode`,
    /// `is_builder`) to tell these apart.
    Transport(reqwest::Error),
    /// The server responded with a structured API error code.
    Service {
        /// The machine-readable error code from the API response.
        code: C,
    },
    /// The server answered with an error status and a body that is not an
    /// API error envelope, such as the HTML page a proxy sends with a 502.
    Http {
        /// The HTTP status code.
        status: u16,
        /// The response body, decoded as UTF-8 with invalid bytes replaced.
        body: String,
    },
}

/// An error that can occur during
/// [`AppResource::commit`](crate::resources::AppResource::commit).
///
/// Committing a file requires building a multipart HTTP request, which may
/// fail for reasons beyond an API error. This enum wraps both cases.
#[derive(Debug)]
pub enum CommitError {
    /// An API-level or transport-level error occurred.
    Api(ApiError<PostAppCommitError>),
    /// An I/O error occurred while reading the bytes to be committed.
    #[deprecated(
        since = "0.6.0",
        note = "never returned: `commit` takes bytes already read, so \
                reading the file is the caller's step"
    )]
    Io(std::io::Error),
}

impl CommitError {
    /// Returns `true` when the commit can be sent again unchanged, as
    /// [`ApiError::is_retryable`] decides for the wrapped error.
    pub fn is_retryable(&self) -> bool {
        match self {
            CommitError::Api(e) => e.is_retryable(),
            #[allow(deprecated)]
            CommitError::Io(_) => false,
        }
    }
}

impl std::fmt::Display for CommitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommitError::Api(e) => e.fmt(f),
            #[allow(deprecated)]
            CommitError::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}

impl std::error::Error for CommitError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CommitError::Api(e) => Some(e),
            #[allow(deprecated)]
            CommitError::Io(e) => Some(e),
        }
    }
}

impl<C: std::fmt::Debug> std::fmt::Display for ApiError<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::Transport(e) => write!(f, "transport error: {e}"),
            ApiError::Service { code } => write!(f, "service error: {code:?}"),
            ApiError::Http { status, .. } => {
                write!(f, "unexpected HTTP {status} response")
            }
        }
    }
}

impl<C: std::fmt::Debug> std::error::Error for ApiError<C> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ApiError::Transport(e) => Some(e),
            ApiError::Service { .. } | ApiError::Http { .. } => None,
        }
    }
}

impl<C: ServiceErrorCode> ApiError<C> {
    /// Returns `true` when the request can be sent again unchanged: a
    /// [`Service`](ApiError::Service) code that
    /// [`ErrorCode::is_retryable`] accepts, a transport failure to
    /// connect, where the request never reached the server, or an
    /// [`Http`](ApiError::Http) status of 429 or 503, which say the request
    /// was not processed.
    ///
    /// Timeouts are not included, nor a 502 or 504 from a proxy: the
    /// server may have already acted on the request.
    pub fn is_retryable(&self) -> bool {
        match self {
            ApiError::Transport(e) => e.is_connect(),
            ApiError::Service { code } => code.is_retryable(),
            ApiError::Http { status, .. } => retryable_status(*status),
        }
    }
}

impl<C: ServiceErrorCode> ApiError<C> {
    /// The same error with its code read as `D`, for a method that combines
    /// routes and answers with their union.
    pub(crate) fn recode<D: ServiceErrorCode>(self) -> ApiError<D> {
        match self {
            ApiError::Transport(e) => ApiError::Transport(e),
            ApiError::Service { code } => ApiError::Service {
                code: D::from_wire(code.erase().as_str().to_owned()),
            },
            ApiError::Http { status, body } => ApiError::Http { status, body },
        }
    }
}

impl ApiError<ErrorCode> {
    /// Same as the route-scoped `is_retryable`, for the type-erased
    /// error.
    pub fn is_retryable(&self) -> bool {
        match self {
            ApiError::Transport(e) => e.is_connect(),
            ApiError::Service { code } => code.is_retryable(),
            ApiError::Http { status, .. } => retryable_status(*status),
        }
    }
}

fn retryable_status(status: u16) -> bool {
    matches!(status, 429 | 503)
}

impl<C> From<reqwest::Error> for ApiError<C> {
    fn from(err: reqwest::Error) -> Self {
        ApiError::Transport(err)
    }
}

impl<C: ServiceErrorCode> From<ApiError<C>> for ApiError<ErrorCode> {
    fn from(err: ApiError<C>) -> Self {
        match err {
            ApiError::Transport(e) => ApiError::Transport(e),
            ApiError::Service { code } => {
                ApiError::Service { code: code.erase() }
            }
            ApiError::Http { status, body } => ApiError::Http { status, body },
        }
    }
}

/// Kept for compatibility; the crate never produces
/// [`CommitError::Io`].
impl From<std::io::Error> for CommitError {
    fn from(err: std::io::Error) -> Self {
        #[allow(deprecated)]
        CommitError::Io(err)
    }
}

impl From<reqwest::Error> for CommitError {
    fn from(err: reqwest::Error) -> Self {
        CommitError::Api(ApiError::from(err))
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::{
        ApiError, CommitError, ErrorCode, GetAppEnvsError, GetAppError,
        GetObjectsInfoError, PostAppCommitError, PostAppsError,
    };

    #[tokio::test]
    async fn api_error_display_transport() {
        let reqwest_err = reqwest::get("http://0.0.0.0:1").await.unwrap_err();
        let err: ApiError = ApiError::Transport(reqwest_err);
        assert!(err.to_string().starts_with("transport error:"));
    }

    #[test]
    fn api_error_display_service() {
        let err: ApiError = ApiError::Service {
            code: ErrorCode::from("RATE_LIMITED"),
        };
        assert!(err.to_string().starts_with("service error:"));
    }

    #[tokio::test]
    async fn api_error_source_transport_is_some() {
        let reqwest_err = reqwest::get("http://0.0.0.0:1").await.unwrap_err();
        let err: ApiError = ApiError::Transport(reqwest_err);
        assert!(err.source().is_some());
    }

    #[tokio::test]
    async fn connect_failure_is_retryable() {
        let reqwest_err = reqwest::get("http://0.0.0.0:1").await.unwrap_err();
        assert!(reqwest_err.is_connect());
        let err: ApiError<GetAppError> = ApiError::Transport(reqwest_err);
        assert!(err.is_retryable());
        assert!(ApiError::<ErrorCode>::from(err).is_retryable());
    }

    #[tokio::test]
    async fn other_transport_failures_are_not_retryable() {
        let reqwest_err = reqwest::get("not a url").await.unwrap_err();
        assert!(!reqwest_err.is_connect());
        let err: ApiError<GetAppError> = ApiError::Transport(reqwest_err);
        assert!(!err.is_retryable());
        assert!(!ApiError::<ErrorCode>::from(err).is_retryable());
    }

    #[test]
    fn service_error_is_retryable_by_its_code() {
        let busy: ApiError<PostAppsError> = ApiError::Service {
            code: PostAppsError::UploadBusy,
        };
        let missing: ApiError = ApiError::Service {
            code: ErrorCode::from("APP_NOT_FOUND"),
        };
        assert!(busy.is_retryable());
        assert!(!missing.is_retryable());
    }

    #[test]
    fn api_error_source_service_is_none() {
        let err: ApiError = ApiError::Service {
            code: ErrorCode::from("NOT_FOUND"),
        };
        assert!(err.source().is_none());
    }

    #[test]
    #[allow(deprecated)]
    fn commit_error_from_io_error() {
        let io = std::io::Error::new(std::io::ErrorKind::NotFound, "missing");
        let err = CommitError::from(io);
        assert!(matches!(err, CommitError::Io(_)));
        assert!(!err.is_retryable());
        assert_eq!(err.to_string(), "I/O error: missing");
        assert!(err.source().is_some());
    }

    #[test]
    fn commit_error_retries_and_shows_the_api_error() {
        let busy = CommitError::Api(ApiError::Service {
            code: PostAppCommitError::UploadBusy,
        });
        let invalid = CommitError::Api(ApiError::Service {
            code: PostAppCommitError::InvalidPath,
        });
        assert!(busy.is_retryable());
        assert!(!invalid.is_retryable());
        assert!(busy.to_string().starts_with("service error:"));
        assert!(busy.source().is_some());
    }

    #[test]
    fn http_error_shows_status_and_retries_gateway_failures() {
        let http = |status| -> ApiError<GetAppError> {
            ApiError::Http {
                status,
                body: "<html>Bad Gateway</html>".into(),
            }
        };
        assert_eq!(http(502).to_string(), "unexpected HTTP 502 response");
        assert!(http(502).source().is_none());
        for status in [429, 503] {
            assert!(http(status).is_retryable(), "{status}");
            assert!(ApiError::<ErrorCode>::from(http(status)).is_retryable());
        }
        for status in [400, 404, 500, 502, 504] {
            assert!(!http(status).is_retryable(), "{status}");
            assert!(!ApiError::<ErrorCode>::from(http(status)).is_retryable());
        }
        let ApiError::<ErrorCode>::Http { status, body } = http(503).into()
        else {
            panic!("Http lost in the conversion");
        };
        assert_eq!((status, body.as_str()), (503, "<html>Bad Gateway</html>"));
    }

    #[tokio::test]
    async fn commit_error_from_reqwest_error() {
        let reqwest_err = reqwest::get("http://0.0.0.0:1").await.unwrap_err();
        let err = CommitError::from(reqwest_err);
        assert!(matches!(err, CommitError::Api(ApiError::Transport(_))));
    }

    #[test]
    fn code_is_known_distinguishes_catalogued_from_unknown() {
        assert!(super::code_is_known::<GetObjectsInfoError>(
            "OBJECT_NOT_FOUND"
        ));
        assert!(!super::code_is_known::<GetObjectsInfoError>(
            "SOME_FUTURE_CODE"
        ));
    }

    /// The blanket `From<ApiError<C>>` must preserve a `Transport` error
    /// as-is, not just convert `Service` codes: the composition test
    /// above only ever propagates `Service` errors through `?`, so this
    /// covers the other arm of that `match` on its own.
    #[tokio::test]
    async fn blanket_from_preserves_transport_variant() {
        let reqwest_err = reqwest::get("http://0.0.0.0:1").await.unwrap_err();
        fn blob_op(
            e: reqwest::Error,
        ) -> Result<(), ApiError<GetObjectsInfoError>> {
            Err(ApiError::Transport(e))
        }
        fn composed(e: reqwest::Error) -> Result<(), ApiError> {
            blob_op(e)?;
            Ok(())
        }
        assert!(matches!(composed(reqwest_err), Err(ApiError::Transport(_))));
    }

    #[test]
    fn question_mark_composes_across_domains() {
        fn blob_op() -> Result<(), ApiError<GetObjectsInfoError>> {
            Err(ApiError::Service {
                code: GetObjectsInfoError::ObjectNotFound,
            })
        }
        fn env_op() -> Result<(), ApiError<GetAppEnvsError>> {
            Err(ApiError::Service {
                code: GetAppEnvsError::Unknown("APPLICATION_STOPPING".into()),
            })
        }
        fn composed(pick_blob: bool) -> Result<(), ApiError> {
            if pick_blob {
                blob_op()?
            } else {
                env_op()?
            }
            Ok(())
        }
        match composed(true) {
            Err(ApiError::Service { code }) => {
                assert!(code == GetObjectsInfoError::ObjectNotFound);
                assert!(code == "OBJECT_NOT_FOUND");
            }
            other => panic!("expected service error, got {other:?}"),
        }
        match composed(false) {
            Err(ApiError::Service { code }) => {
                assert!(code == "APPLICATION_STOPPING");
            }
            other => panic!("expected service error, got {other:?}"),
        }
    }
}
