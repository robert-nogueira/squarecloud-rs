use std::collections::HashMap;

use crate::http::{
    endpoints::apps::envs::{
        DeleteAppEnvs, GetAppEnvs, PostAppEnvs, PutAppEnvs,
    },
    errors::{
        ApiError, DeleteAppEnvsError, GetAppEnvsError, PostAppEnvsError,
        PutAppEnvsError,
    },
};

use super::AppResource;

impl AppResource {
    /// Returns all environment variables currently set on the application.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn list_envs(
        &self,
    ) -> Result<HashMap<String, String>, ApiError<GetAppEnvsError>> {
        self.client.send(GetAppEnvs { app_id: &self.id }).await
    }

    /// Adds or updates the given environment variables without affecting any
    /// keys that are not present in `envs`.
    ///
    /// Returns the complete map of environment variables after the upsert.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Service`] with
    /// [`PostAppEnvsError::InvalidEnvContent`] if a key or value is rejected,
    /// or [`ApiError::Transport`] if the request fails or the reply does not
    /// decode.
    ///
    /// Safe to retry, checked with [`ApiError::is_retryable`]:
    /// [`PostAppEnvsError::EnvBusy`] (another request is changing the
    /// variables), [`PostAppEnvsError::ReadFailed`], [`PostAppEnvsError::WriteFailed`],
    /// [`PostAppEnvsError::RateLimited`] and
    /// [`PostAppEnvsError::DatabaseUnavailable`].
    pub async fn upsert_envs(
        &self,
        envs: &HashMap<String, String>,
    ) -> Result<HashMap<String, String>, ApiError<PostAppEnvsError>> {
        self.client
            .send(PostAppEnvs {
                app_id: &self.id,
                envs,
            })
            .await
    }

    /// Replaces all environment variables with exactly the given map.
    ///
    /// Any variables that exist on the application but are absent from `envs`
    /// will be deleted. Returns the resulting environment map.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    ///
    /// Safe to retry, checked with [`ApiError::is_retryable`]:
    /// [`PutAppEnvsError::EnvBusy`] (another request is changing the
    /// variables), [`PutAppEnvsError::ReadFailed`], [`PutAppEnvsError::WriteFailed`],
    /// [`PutAppEnvsError::RateLimited`] and
    /// [`PutAppEnvsError::DatabaseUnavailable`].
    pub async fn overwrite_envs(
        &self,
        envs: &HashMap<String, String>,
    ) -> Result<HashMap<String, String>, ApiError<PutAppEnvsError>> {
        self.client
            .send(PutAppEnvs {
                app_id: &self.id,
                envs,
            })
            .await
    }

    /// Deletes the environment variables whose keys are listed in `envs`.
    ///
    /// Keys that do not exist are silently ignored. Returns the environment
    /// map after the deletions.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    ///
    /// Safe to retry, checked with [`ApiError::is_retryable`]:
    /// [`DeleteAppEnvsError::EnvBusy`] (another request is changing the
    /// variables), [`DeleteAppEnvsError::ReadFailed`], [`DeleteAppEnvsError::WriteFailed`],
    /// [`DeleteAppEnvsError::RateLimited`] and
    /// [`DeleteAppEnvsError::DatabaseUnavailable`].
    pub async fn delete_envs(
        &self,
        envs: &[String],
    ) -> Result<HashMap<String, String>, ApiError<DeleteAppEnvsError>> {
        self.client
            .send(DeleteAppEnvs {
                app_id: &self.id,
                keys: envs,
            })
            .await
    }
}
