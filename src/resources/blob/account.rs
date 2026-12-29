use crate::{
    http::{
        endpoints::blob::{
            DeleteShares, GetAccountSettings, GetS3Credentials, GetShares,
            PostShares, PostUploadTokens, PutAccountSettings,
        },
        errors::{
            ApiError, DeleteSharesError, GetAccountSettingsError,
            GetS3CredentialsError, GetSharesError, PostSharesError,
            PostUploadTokensError, PutAccountSettingsError,
        },
    },
    types::{
        BlobPrefixRule, BlobRule, BlobS3Credentials, BlobShare, BlobShareInfo,
        BlobShareOptions, BlobUploadToken, BlobUploadTokenCreated,
    },
};

use super::BlobResource;

impl BlobResource {
    /// Returns the account's rules per prefix: defaults and limits for the
    /// files under each one.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn rules(
        &self,
    ) -> Result<Vec<BlobPrefixRule>, ApiError<GetAccountSettingsError>> {
        let reply = self.client.send(GetAccountSettings).await?;
        Ok(reply.rules)
    }

    /// Saves `rules` in place of the account's current ones, and returns
    /// them as saved. To change one rule, read them with
    /// [`rules`](Self::rules), turn each into a [`BlobRule`] with `From`
    /// and send them all back.
    ///
    /// Up to 5 rules on Hobby and Standard, 10 on Pro and 20 on Enterprise.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error, such as
    /// [`PutAccountSettingsError::DuplicateRulePrefix`] or
    /// [`PutAccountSettingsError::UpgradeRequired`] when the plan allows fewer
    /// rules or not one of their options.
    pub async fn set_rules(
        &self,
        rules: &[BlobRule],
    ) -> Result<Vec<BlobPrefixRule>, ApiError<PutAccountSettingsError>> {
        let reply = self.client.send(PutAccountSettings { rules }).await?;
        Ok(reply.rules)
    }

    /// Creates a short-lived upload token, so a browser can upload straight
    /// to Blob Storage without the API key: it sends the token as its
    /// `Authorization` header to the upload route.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error, such as
    /// [`PostUploadTokensError::InvalidExpiresIn`] or
    /// [`PostUploadTokensError::UploadTokenTooLarge`].
    pub async fn create_upload_token(
        &self,
        token: BlobUploadToken,
    ) -> Result<BlobUploadTokenCreated, ApiError<PostUploadTokensError>> {
        self.client.send(PostUploadTokens { token: &token }).await
    }

    /// Creates a share link for `object` (its id), revocable with
    /// [`revoke_share`](Self::revoke_share). The file itself is not
    /// changed.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error, such as
    /// [`PostSharesError::ObjectNotFound`],
    /// [`PostSharesError::TooManyShares`] (1000 active links) or
    /// [`PostSharesError::UpgradeRequired`] for a password outside Pro and
    /// Enterprise.
    pub async fn create_share(
        &self,
        object: &str,
        options: BlobShareOptions,
    ) -> Result<BlobShare, ApiError<PostSharesError>> {
        self.client
            .send(PostShares {
                object,
                options: &options,
            })
            .await
    }

    /// Lists the account's share links still valid.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn shares(
        &self,
    ) -> Result<Vec<BlobShareInfo>, ApiError<GetSharesError>> {
        let reply = self.client.send(GetShares).await?;
        Ok(reply.shares)
    }

    /// Revokes a share link by its id: the link answers `404` from then
    /// on, and the file is kept. Returns `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with
    /// [`DeleteSharesError::ShareNotFound`] when the link expired or was
    /// already revoked.
    pub async fn revoke_share(
        &self,
        id: &str,
    ) -> Result<bool, ApiError<DeleteSharesError>> {
        self.client.send(DeleteShares { id }).await.map(|_| true)
    }

    /// Returns the S3 key pair of the API key, to use S3 tools with Blob
    /// Storage. The pair has the key's access and expires with it.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error, such as
    /// [`GetS3CredentialsError::MissingScope`] when the key has neither
    /// `blob:read` nor `blob:write`, or [`GetS3CredentialsError::RateLimited`]
    /// past 10 requests an hour.
    pub async fn s3_credentials(
        &self,
    ) -> Result<BlobS3Credentials, ApiError<GetS3CredentialsError>> {
        self.client.send(GetS3Credentials).await
    }
}
