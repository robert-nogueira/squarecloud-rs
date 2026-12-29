use crate::{
    http::{
        endpoints::databases::credentials::{
            GetDatabaseCertificate, PostDatabaseCredentialsResetCertificate,
            PostDatabaseCredentialsResetPassword,
        },
        errors::{
            ApiError, GetDatabaseCertificateError, RedefineCredentialError,
        },
    },
    types::CredentialType,
};

use super::DatabaseResource;

impl DatabaseResource {
    /// Returns the database's TLS file for client connections,
    /// base64-encoded: decoding it gives a PEM holding the private key
    /// followed by the certificate.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn certificate(
        &self,
    ) -> Result<String, ApiError<GetDatabaseCertificateError>> {
        let reply = self
            .client
            .send(GetDatabaseCertificate {
                database_id: &self.id,
            })
            .await?;
        Ok(reply.certificate)
    }

    /// Rotates the specified credential and returns the new value.
    ///
    /// Pass [`CredentialType::Password`] to generate a new password, or
    /// [`CredentialType::Certificate`] to regenerate the TLS client
    /// certificate. The returned string is the new password, or the new TLS
    /// file in the same format as
    /// [`certificate`](DatabaseResource::certificate).
    ///
    /// The API does not return a regenerated certificate, so this method
    /// fetches it with [`certificate`](DatabaseResource::certificate) after
    /// the reset. If that second request fails, the reset already happened:
    /// call `certificate` instead of resetting again.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn redefine_credential(
        &self,
        credential_type: CredentialType,
    ) -> Result<String, ApiError<RedefineCredentialError>> {
        match credential_type {
            CredentialType::Password => {
                let reply = self
                    .client
                    .send(PostDatabaseCredentialsResetPassword {
                        database_id: &self.id,
                    })
                    .await
                    .map_err(ApiError::recode)?;
                Ok(reply.password)
            }
            CredentialType::Certificate => {
                self.client
                    .send(PostDatabaseCredentialsResetCertificate {
                        database_id: &self.id,
                    })
                    .await
                    .map_err(ApiError::recode)?;
                self.certificate().await.map_err(ApiError::recode)
            }
        }
    }
}
