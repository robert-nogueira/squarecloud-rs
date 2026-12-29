use reqwest::Method;
use serde::Deserialize;
use serde_json::json;

use crate::{
    errors::{
        DeleteAppDeployGithubAppError, GetAppCurrentDeploymentError,
        GetAppDeploymentsError, PostAppDeployGithubAppError,
        PostAppDeployWebhookError,
    },
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
    types::{Deploy, DeployHistory, DeployIntegration, LinkedRepository},
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppDeployments<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppCurrentDeployment<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppDeployWebhook<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppDeployGithubApp<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteAppDeployGithubApp<'static>>()
}

pub(crate) struct GetAppDeployments<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppDeployments<'_> {
    type Data = DeployHistory;
    type Error = GetAppDeploymentsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/deployments";

    fn path(&self) -> String {
        format!("/apps/{}/deployments", self.app_id)
    }
}

pub(crate) struct GetAppCurrentDeployment<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppCurrentDeployment<'_> {
    type Data = Deploy;
    type Error = GetAppCurrentDeploymentError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/deployments/current";

    fn path(&self) -> String {
        format!("/apps/{}/deployments/current", self.app_id)
    }
}

/// [`GetAppCurrentDeployment`] read for its integration fields.
pub(crate) struct GetAppDeployIntegration<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppDeployIntegration<'_> {
    type Data = DeployIntegration;
    type Error = GetAppCurrentDeploymentError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/deployments/current";

    fn path(&self) -> String {
        format!("/apps/{}/deployments/current", self.app_id)
    }
}

#[derive(Deserialize)]
pub(crate) struct Webhook {
    pub webhook: String,
}

pub(crate) struct PostAppDeployWebhook<'a> {
    pub app_id: &'a str,
    pub access_token: &'a str,
}

impl Endpoint for PostAppDeployWebhook<'_> {
    type Data = Webhook;
    type Error = PostAppDeployWebhookError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/deploy/webhook";

    fn path(&self) -> String {
        format!("/apps/{}/deploy/webhook", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "access_token": self.access_token }))
    }
}

/// [`PostAppDeployWebhook`] with the `"@"` token, which removes the
/// integration and answers no webhook.
pub(crate) struct PostAppDeployWebhookRemove<'a> {
    pub app_id: &'a str,
}

impl Endpoint for PostAppDeployWebhookRemove<'_> {
    type Data = NoData;
    type Error = PostAppDeployWebhookError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/deploy/webhook";

    fn path(&self) -> String {
        format!("/apps/{}/deploy/webhook", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "access_token": "@" }))
    }
}

#[derive(Deserialize)]
pub(crate) struct Linked {
    pub repository: LinkedRepository,
}

pub(crate) struct PostAppDeployGithubApp<'a> {
    pub app_id: &'a str,
    pub repository: &'a str,
    pub branch: &'a str,
}

impl Endpoint for PostAppDeployGithubApp<'_> {
    type Data = Linked;
    type Error = PostAppDeployGithubAppError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/deploy/github-app";

    fn path(&self) -> String {
        format!("/apps/{}/deploy/github-app", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({
            "repositoryName": self.repository,
            "repositoryBranch": self.branch,
        }))
    }
}

pub(crate) struct DeleteAppDeployGithubApp<'a> {
    pub app_id: &'a str,
}

impl Endpoint for DeleteAppDeployGithubApp<'_> {
    type Data = NoData;
    type Error = DeleteAppDeployGithubAppError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/apps/{app_id}/deploy/github-app";

    fn path(&self) -> String {
        format!("/apps/{}/deploy/github-app", self.app_id)
    }
}
