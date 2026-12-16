use std::borrow::Cow;

use reqwest::{
    Client as ReqwestClient, Request, Response,
    header::{HeaderMap, HeaderValue},
    multipart::{Form, Part},
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::json;

use super::{
    Endpoint,
    errors::{
        AccountErrorCode, ApiError, AppErrorCode, DatabaseErrorCode,
        NetworkErrorCode, ServiceErrorCode, ServiceStatusErrorCode,
        SnapshotErrorCode, UploadErrorCode, WorkspaceErrorCode,
    },
};
use crate::{
    resources::{
        AppResource, BlobResource, DatabaseResource, WorkspaceResource,
    },
    types::{
        AccountInfo, AppDomain, Database, DatabaseType, LoadBalancers,
        NewWorkspace, RuntimeStatsListItem, ServiceStatus, Snapshot,
        SnapshotScope, UploadedApp, WorkspaceInfo,
    },
};

/// Raw envelope returned by every SquareCloud API endpoint.
///
/// The wire format uses `"status": "success"` or `"status": "error"` as the
/// discriminator. Callers convert it to a `Result` using
/// [`ApiResponse::into_result_t`] or [`ApiResponse::into_bool_result`],
/// which parse the raw error code string into the domain-scoped error
/// code enum `C` chosen by the caller's return type.
///
/// `response` is required unless `T` is an `Option`, so a success envelope
/// missing the data a method expects fails to decode instead of reaching
/// the caller. Actions that return no data use [`NoData`].
#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum ApiResponse<T> {
    Success { response: T },
    Error { code: String },
}

/// Response type for actions whose success carries no data, or data the
/// crate ignores.
pub(crate) type NoData = Option<serde::de::IgnoredAny>;

/// Why a reply produced no envelope. Converts into [`ApiError`] (and
/// `CommitError`) with `?`.
#[derive(Debug)]
pub(crate) enum ReplyError {
    Transport(reqwest::Error),
    Http { status: u16, body: String },
}

impl From<reqwest::Error> for ReplyError {
    fn from(err: reqwest::Error) -> Self {
        ReplyError::Transport(err)
    }
}

impl<C> From<ReplyError> for ApiError<C> {
    fn from(err: ReplyError) -> Self {
        match err {
            ReplyError::Transport(e) => ApiError::Transport(e),
            ReplyError::Http { status, body } => {
                ApiError::Http { status, body }
            }
        }
    }
}

impl From<ReplyError> for crate::CommitError {
    fn from(err: ReplyError) -> Self {
        crate::CommitError::Api(err.into())
    }
}

/// Decodes `response` as `R`. A success status that does not decode is a
/// transport (decode) error. An error status is read as `R` only when
/// `is_error` accepts the decoded value, such as an API error envelope;
/// anything else, an HTML page from a proxy for instance, becomes
/// [`ReplyError::Http`].
pub(crate) async fn read_reply<R: DeserializeOwned>(
    response: Response,
    is_error: impl FnOnce(&R) -> bool,
) -> Result<R, ReplyError> {
    let status = response.status();
    if status.is_success() {
        return Ok(response.json().await?);
    }
    let bytes = response.bytes().await?;
    match serde_json::from_slice::<R>(&bytes) {
        Ok(reply) if is_error(&reply) => Ok(reply),
        _ => Err(ReplyError::Http {
            status: status.as_u16(),
            body: String::from_utf8_lossy(&bytes).into_owned(),
        }),
    }
}

impl<T: DeserializeOwned> ApiResponse<T> {
    /// [`read_reply`] for the standard envelope.
    pub(crate) async fn read(response: Response) -> Result<Self, ReplyError> {
        read_reply(response, |reply| {
            matches!(reply, ApiResponse::Error { .. })
        })
        .await
    }
}

impl<T> ApiResponse<T> {
    /// Returns the `response` field on success, or maps the error code to
    /// [`ApiError::Service`].
    pub fn into_result_t<C: ServiceErrorCode>(self) -> Result<T, ApiError<C>> {
        match self {
            ApiResponse::Error { code } => Err(ApiError::Service {
                code: C::from_wire(code),
            }),
            ApiResponse::Success { response } => Ok(response),
        }
    }
}

impl ApiResponse<NoData> {
    /// Returns `Ok(true)` on success, or propagates the API error code.
    ///
    /// Only defined for [`NoData`], so an action cannot require a
    /// `response` field the API does not send.
    pub fn into_bool_result<C: ServiceErrorCode>(
        self,
    ) -> Result<bool, ApiError<C>> {
        match self {
            ApiResponse::Success { .. } => Ok(true),
            ApiResponse::Error { code } => Err(ApiError::Service {
                code: C::from_wire(code),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ApiResponse;
    use crate::http::errors::{ApiError, AppErrorCode};

    #[test]
    fn into_result_t_success_returns_inner_value() {
        let resp: ApiResponse<u32> = ApiResponse::Success { response: 42 };
        assert_eq!(resp.into_result_t::<AppErrorCode>().unwrap(), 42);
    }

    #[test]
    fn into_result_t_error_returns_service_error() {
        let resp: ApiResponse<u32> = ApiResponse::Error {
            code: "APP_NOT_FOUND".to_owned(),
        };
        assert!(matches!(
            resp.into_result_t::<AppErrorCode>(),
            Err(ApiError::Service {
                code: AppErrorCode::AppNotFound
            })
        ));
    }

    #[test]
    fn no_data_accepts_missing_null_and_any_response() {
        for body in [
            r#"{"status":"success"}"#,
            r#"{"status":"success","response":null}"#,
            r#"{"status":"success","response":{"ok":true}}"#,
        ] {
            let resp: ApiResponse<super::NoData> =
                serde_json::from_str(body).expect(body);
            assert!(
                resp.into_bool_result::<AppErrorCode>().unwrap(),
                "{body}"
            );
        }
    }

    #[test]
    fn into_bool_result_success_returns_true() {
        let resp: ApiResponse<super::NoData> =
            ApiResponse::Success { response: None };
        assert!(resp.into_bool_result::<AppErrorCode>().unwrap());
    }

    #[test]
    fn into_bool_result_error_returns_service_error() {
        let resp: ApiResponse<super::NoData> = ApiResponse::Error {
            code: "RATE_LIMITED".to_owned(),
        };
        assert!(matches!(
            resp.into_bool_result::<AppErrorCode>(),
            Err(ApiError::Service {
                code: AppErrorCode::RateLimited
            })
        ));
    }
}

/// Authenticated HTTP client for the SquareCloud API.
///
/// `Client` is the root entry point for this library. Construct one with
/// [`Client::new`], passing your API token explicitly, then call methods
/// directly for account-wide operations, or use the resource factory
/// methods ([`app`](Client::app), [`database`](Client::database),
/// [`workspace`](Client::workspace)) to obtain handles scoped to a specific
/// entity.
///
/// # Cloning
///
/// `Client` implements [`Clone`]. The underlying HTTP connection pool
/// (from [`reqwest`]) is shared across clones, so cloning is cheap. The
/// factory methods [`app`](Client::app), [`database`](Client::database),
/// and [`workspace`](Client::workspace) clone the client internally:
///
/// ```no_run
/// # use squarecloud::Client;
/// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let client = Client::new(std::env::var("API_TOKEN")?);
/// let me = client.me().await?;
/// let app = client.app("my-app-id");   // client still usable after this
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct Client {
    /// Base URL for all API requests. Defaults to `https://api.squarecloud.app/v2`.
    /// Override this field to point the client at a different endpoint.
    pub base_url: String,
    /// Base URL for the Blob Storage API. Defaults to
    /// `https://blob.squarecloud.app/v1`. Override to redirect blob calls to a
    /// mock server in tests.
    pub blob_base_url: String,
    pub(crate) http_client: ReqwestClient,
}

impl Client {
    /// Creates a new `Client` authenticated with the given API token.
    ///
    /// The token is set as the default `Authorization` header on all
    /// subsequent requests. Sourcing the token (from an environment
    /// variable, a `.env` file, a secrets manager, or anywhere else) is the
    /// caller's responsibility: this crate never reads the environment or
    /// any file on its own.
    ///
    /// # Panics
    ///
    /// Panics if `token` is not a valid HTTP header value (e.g. it contains
    /// non-ASCII or control characters).
    pub fn new(token: impl Into<String>) -> Client {
        let mut headers = HeaderMap::new();
        headers.append(
            "Authorization",
            HeaderValue::from_str(&token.into()).unwrap(),
        );
        let builder = ReqwestClient::builder()
            .default_headers(headers)
            .user_agent(concat!(
                env!("CARGO_PKG_NAME"),
                "/",
                env!("CARGO_PKG_VERSION")
            ))
            .http1_only();
        // An explicit `rustls-tls` wins when the default `native-tls` is
        // also enabled; reqwest would otherwise pick native-tls.
        #[cfg(feature = "rustls-tls")]
        let builder = builder.use_rustls_tls();
        let client: ReqwestClient = builder.build().unwrap();
        Client {
            base_url: "https://api.squarecloud.app/v2".to_string(),
            blob_base_url: "https://blob.squarecloud.app/v1".to_string(),
            http_client: client,
        }
    }

    pub(crate) fn url(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.base_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }

    pub(crate) async fn execute_request<T: DeserializeOwned>(
        &self,
        request: Request,
    ) -> Result<ApiResponse<T>, ReplyError> {
        let response = self.http_client.execute(request).await?;
        ApiResponse::read(response).await
    }

    pub(crate) async fn request_endpoint<T: DeserializeOwned>(
        &self,
        endpoint: Endpoint,
    ) -> Result<ApiResponse<T>, ReplyError> {
        let mut req = self
            .http_client
            .request(endpoint.method, self.url(&endpoint.path));
        if let Some(body) = endpoint.json_body {
            req = req.json(&body);
        }
        ApiResponse::read(req.send().await?).await
    }

    /// Returns a resource handle scoped to the application identified by `id`.
    ///
    /// The client is cloned internally; it remains usable for additional calls
    /// after this returns.
    pub fn app(&self, id: &str) -> AppResource {
        AppResource::new(self.clone(), id)
    }

    /// Returns a resource handle scoped to the workspace identified by `id`.
    pub fn workspace(&self, id: &str) -> WorkspaceResource {
        WorkspaceResource::new(self.clone(), id)
    }

    /// Returns a resource handle scoped to the database identified by `id`.
    pub fn database(&self, id: &str) -> DatabaseResource {
        DatabaseResource::new(self.clone(), id)
    }

    /// Returns a handle to the Blob Storage API.
    ///
    /// All blob operations use `blob_base_url` as their base URL
    /// (`https://blob.squarecloud.app/v1` by default).
    pub fn blob(&self) -> BlobResource {
        BlobResource::new(self.clone())
    }

    /// Returns the current operational status of the SquareCloud platform.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with
    /// [`ServiceStatusErrorCode::InternalServerError`] if the platform cannot
    /// report its own status. Unlike every other endpoint, the success payload
    /// here is not wrapped in the standard envelope, so the two shapes are
    /// told apart by the error envelope's `code` field.
    pub async fn service_status(
        &self,
    ) -> Result<ServiceStatus, ApiError<ServiceStatusErrorCode>> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Reply {
            Error { code: String },
            Ok(ServiceStatus),
        }
        let endpoint = Endpoint::service_status();
        let req = self
            .http_client
            .request(endpoint.method, self.url(&endpoint.path));
        let reply = read_reply(req.send().await?, |reply| {
            matches!(reply, Reply::Error { .. })
        })
        .await?;
        match reply {
            Reply::Ok(status) => Ok(status),
            Reply::Error { code } => Err(ApiError::Service {
                code: ServiceStatusErrorCode::from_wire(code),
            }),
        }
    }

    /// Returns the account information associated with the current API token.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the token is invalid
    /// ([`AccountErrorCode::InvalidAccessToken`]).
    pub async fn me(&self) -> Result<AccountInfo, ApiError<AccountErrorCode>> {
        self.request_endpoint::<AccountInfo>(Endpoint::me())
            .await?
            .into_result_t()
    }

    /// Uploads a new application from a ZIP archive and returns its metadata.
    ///
    /// The `bytes` parameter accepts any value that converts to a
    /// `Cow<'static, [u8]>`, such as a `Vec<u8>` read from disk. The archive
    /// must contain a valid `squarecloud.app` configuration file at its root.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Service`] with codes such as
    /// [`UploadErrorCode::InvalidFile`], [`UploadErrorCode::InvalidFilename`]
    /// or [`UploadErrorCode::InvalidContentType`] if the archive is
    /// malformed, [`UploadErrorCode::InsufficientMemory`] if the account's
    /// memory quota does not cover the app, or
    /// [`UploadErrorCode::FileTooLarge`] past the 100 MB limit. Returns
    /// [`ApiError::Transport`] if the request fails or the reply does not
    /// decode.
    ///
    /// Safe to retry, checked with [`ApiError::is_retryable`]:
    /// [`UploadErrorCode::UploadBusy`] (too many uploads are being
    /// processed), [`UploadErrorCode::ClusterMaintenanceTryLater`],
    /// [`UploadErrorCode::KeepCalm`], [`UploadErrorCode::RateLimited`] and
    /// [`UploadErrorCode::DatabaseUnavailable`]. The validation codes and
    /// [`UploadErrorCode::UploadFailed`] are not classified as retryable.
    pub async fn upload_app(
        &self,
        bytes: impl Into<Cow<'static, [u8]>>,
    ) -> Result<UploadedApp, ApiError<UploadErrorCode>> {
        let endpoint = Endpoint::upload_app();
        let form = Form::new().part(
            "file",
            Part::bytes(bytes)
                .file_name("app.zip")
                .mime_str("application/zip")
                .unwrap(),
        );

        let request = endpoint
            .request_builder(&self.http_client, &self.base_url)
            .multipart(form)
            .build()?;
        self.execute_request(request).await?.into_result_t()
    }

    /// Returns all hostnames across every application owned by the account.
    ///
    /// Each [`AppDomain`] entry contains the owning `app_id`, the
    /// `hostname`, and whether it is a `"subdomain"` or `"custom"` domain.
    /// Applications without a web-accessible domain (workers, bots) are
    /// excluded.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn all_domains(
        &self,
    ) -> Result<Vec<AppDomain>, ApiError<NetworkErrorCode>> {
        self.request_endpoint(Endpoint::app_domains())
            .await?
            .into_result_t()
    }

    /// Returns the account's custom domains grouped by hostname, with the
    /// applications serving each one.
    ///
    /// A group with two or more applications is an active load balancer.
    /// The returned [`LoadBalancers::limit`] is the plan's cap on
    /// applications sharing one domain (2 on Standard, 5 on Pro, 10 on
    /// Enterprise); check it before attaching another application with
    /// [`set_custom_domain`](crate::resources::AppResource::set_custom_domain).
    /// Rate limited to 20 requests per 60 seconds per user.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn load_balancers(
        &self,
    ) -> Result<LoadBalancers, ApiError<NetworkErrorCode>> {
        self.request_endpoint(Endpoint::app_load_balancers())
            .await?
            .into_result_t()
    }

    /// Returns the runtime status of every application owned by the account.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn all_apps_status(
        &self,
    ) -> Result<Vec<RuntimeStatsListItem>, ApiError<AppErrorCode>> {
        self.request_endpoint(Endpoint::all_apps_status(None))
            .await?
            .into_result_t()
    }

    /// Provisions a new managed database and returns its full configuration.
    ///
    /// # Parameters
    ///
    /// - `name`: a human-readable name for the database.
    /// - `memory`: RAM allocation in megabytes, at least the engine's
    ///   minimum (currently 512 for Redis and 1024 for MongoDB, MySQL and
    ///   PostgreSQL).
    /// - `type`: the database engine ([`DatabaseType`]).
    /// - `version`: the engine's major version (currently `"8"` for Redis or
    ///   `"17"` for PostgreSQL, for example), which resolves to its latest
    ///   release. A full version must be the current one.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Service`] with [`DatabaseErrorCode::InvalidMemory`]
    /// or [`DatabaseErrorCode::InsufficientMemory`] if the memory allocation
    /// is not permitted, [`DatabaseErrorCode::InvalidDatabaseVersion`] if
    /// `version` is not the current version or a prefix of it,
    /// [`DatabaseErrorCode::InvalidDatabaseType`] or
    /// [`DatabaseErrorCode::InvalidName`] for a bad type or name, or
    /// [`ApiError::Transport`] if the request fails or the reply does not
    /// decode.
    pub async fn create_database(
        &self,
        name: String,
        memory: u32,
        r#type: DatabaseType,
        version: String,
    ) -> Result<Database, ApiError<DatabaseErrorCode>> {
        let endpoint = Endpoint::create_database();
        let request = endpoint
            .request_builder(&self.http_client, &self.base_url)
            .json(&json!({
                "name": name,
                "memory": memory,
                "type": r#type,
                "version": version}))
            .build()?;
        self.execute_request(request).await?.into_result_t()
    }

    /// Returns a summary of the runtime status for every database owned by
    /// the account.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn all_database_status(
        &self,
    ) -> Result<Vec<RuntimeStatsListItem>, ApiError<DatabaseErrorCode>> {
        self.request_endpoint(Endpoint::all_database_status(None))
            .await?
            .into_result_t()
    }

    /// Creates a new workspace with the given display name and returns its
    /// id and name.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Service`] if the name is invalid or the account has
    /// reached its workspace quota, or [`ApiError::Transport`] if the request
    /// fails or the reply does not decode.
    pub async fn create_workspace(
        &self,
        name: String,
    ) -> Result<NewWorkspace, ApiError<WorkspaceErrorCode>> {
        let endpoint = Endpoint::create_workspace();
        let request = endpoint
            .request_builder(&self.http_client, &self.base_url)
            .json(&json!({"name": name}))
            .build()?;
        self.execute_request(request).await?.into_result_t()
    }

    /// Returns all snapshots owned by the account, optionally filtered by
    /// resource type.
    ///
    /// Pass `Some(SnapshotScope::Applications)` or
    /// `Some(SnapshotScope::Databases)` to restrict the results. Pass `None`
    /// to retrieve snapshots for all resource types.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn all_snapshots(
        &self,
        scope: Option<SnapshotScope>,
    ) -> Result<Vec<Snapshot>, ApiError<SnapshotErrorCode>> {
        self.request_endpoint(Endpoint::list_all_snapshots(scope))
            .await?
            .into_result_t()
    }

    /// Returns all workspaces the account belongs to.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn all_workspaces(
        &self,
    ) -> Result<Vec<WorkspaceInfo>, ApiError<WorkspaceErrorCode>> {
        self.request_endpoint(Endpoint::list_workspaces())
            .await?
            .into_result_t()
    }
}
