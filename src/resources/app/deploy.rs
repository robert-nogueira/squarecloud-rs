use crate::{
    http::{
        endpoints::apps::deploys::{
            DeleteAppDeployGithubApp, GetAppCurrentDeployment,
            GetAppDeployIntegration, GetAppDeployments,
            PostAppDeployGithubApp, PostAppDeployWebhook,
            PostAppDeployWebhookRemove,
        },
        errors::{
            ApiError, DeleteAppDeployGithubAppError,
            GetAppCurrentDeploymentError, GetAppDeploymentsError,
            PostAppDeployGithubAppError, PostAppDeployWebhookError,
        },
    },
    types::{Deploy, DeployIntegration, LinkedRepository},
};

use super::AppResource;

impl AppResource {
    /// Returns metadata about the most recently completed deployment.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    #[deprecated(
        since = "0.5.3",
        note = "the API answers this route with the Git integration, which `Deploy` cannot hold, so every field is `None`; use `deploy_integration`"
    )]
    pub async fn current_deploy(
        &self,
    ) -> Result<Deploy, ApiError<GetAppCurrentDeploymentError>> {
        self.client
            .send(GetAppCurrentDeployment { app_id: &self.id })
            .await
    }

    /// Returns how the application deploys from Git: the linked GitHub App
    /// repository and the deploy webhook URL, each `None` when not set up.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn deploy_integration(
        &self,
    ) -> Result<DeployIntegration, ApiError<GetAppCurrentDeploymentError>>
    {
        self.client
            .send(GetAppDeployIntegration { app_id: &self.id })
            .await
    }

    /// Returns the full deployment history for the application, ordered from
    /// most recent to oldest.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn list_deploys(
        &self,
    ) -> Result<Vec<Deploy>, ApiError<GetAppDeploymentsError>> {
        let history = self
            .client
            .send(GetAppDeployments { app_id: &self.id })
            .await?;
        Ok(history.into_events())
    }

    /// Registers a webhook integration for deployment events.
    ///
    /// `access_token` is an opaque token issued by the target webhook
    /// provider (e.g. GitHub deployments). On success, returns the canonical
    /// webhook URL that SquareCloud will call on each deploy.
    ///
    /// Passing `"@"` removes the integration instead and returns an empty
    /// string; prefer
    /// [`remove_webhook_integration`](AppResource::remove_webhook_integration).
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Service`] with
    /// [`PostAppDeployWebhookError::InvalidAccessToken`] if the token is
    /// rejected, or [`ApiError::Transport`] if the request fails or the reply
    /// does not decode.
    pub async fn set_webhook_integration(
        &self,
        access_token: String,
    ) -> Result<String, ApiError<PostAppDeployWebhookError>> {
        if access_token == "@" {
            self.client
                .send(PostAppDeployWebhookRemove { app_id: &self.id })
                .await?;
            return Ok(String::new());
        }
        let reply = self
            .client
            .send(PostAppDeployWebhook {
                app_id: &self.id,
                access_token: &access_token,
            })
            .await?;
        Ok(reply.webhook)
    }

    /// Removes the application's webhook integration. Returns `Ok(true)` on
    /// success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn remove_webhook_integration(
        &self,
    ) -> Result<bool, ApiError<PostAppDeployWebhookError>> {
        self.set_webhook_integration("@".to_owned())
            .await
            .map(|_| true)
    }

    /// Links the application to `branch` of `repository` (`owner/name`)
    /// through the Square Cloud GitHub App, so pushes to it deploy the
    /// application.
    ///
    /// The caller's GitHub account must be connected, hold a GitHub App
    /// installation that covers the repository and have write access to
    /// it. A repository and branch can be linked to one application only,
    /// of any account.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with, for example,
    /// [`PostAppDeployGithubAppError::GithubNotConnected`],
    /// [`PostAppDeployGithubAppError::RepositoryNotAvailable`] or
    /// [`PostAppDeployGithubAppError::RepositoryBranchAlreadyConfigured`].
    pub async fn link_github_app(
        &self,
        repository: &str,
        branch: &str,
    ) -> Result<LinkedRepository, ApiError<PostAppDeployGithubAppError>> {
        let linked = self
            .client
            .send(PostAppDeployGithubApp {
                app_id: &self.id,
                repository,
                branch,
            })
            .await?;
        Ok(linked.repository)
    }

    /// Removes the link made by [`link_github_app`](Self::link_github_app).
    /// Returns `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with
    /// [`DeleteAppDeployGithubAppError::GitNotConfigured`] when there is no
    /// link.
    pub async fn unlink_github_app(
        &self,
    ) -> Result<bool, ApiError<DeleteAppDeployGithubAppError>> {
        self.client
            .send(DeleteAppDeployGithubApp { app_id: &self.id })
            .await
            .map(|_| true)
    }
}
