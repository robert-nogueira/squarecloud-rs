use reqwest::Method;
use serde::Deserialize;
use serde_json::json;

use crate::{
    errors::{GetDatabaseCertificateError, PostDatabaseCredentialsResetError},
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
    types::CredentialType,
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetDatabaseCertificate<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostDatabaseCredentialsResetPassword<'static>>()
}

#[derive(Deserialize)]
pub(crate) struct Certificate {
    pub certificate: String,
}

#[derive(Deserialize)]
pub(crate) struct NewPassword {
    pub password: String,
}

pub(crate) struct GetDatabaseCertificate<'a> {
    pub database_id: &'a str,
}

impl Endpoint for GetDatabaseCertificate<'_> {
    type Data = Certificate;
    type Error = GetDatabaseCertificateError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str =
        "/databases/{database_id}/credentials/certificate";

    fn path(&self) -> String {
        format!("/databases/{}/credentials/certificate", self.database_id)
    }
}

pub(crate) struct PostDatabaseCredentialsResetPassword<'a> {
    pub database_id: &'a str,
}

impl Endpoint for PostDatabaseCredentialsResetPassword<'_> {
    type Data = NewPassword;
    type Error = PostDatabaseCredentialsResetError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/databases/{database_id}/credentials/reset";

    fn path(&self) -> String {
        format!("/databases/{}/credentials/reset", self.database_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "reset": CredentialType::Password.as_str() }))
    }
}

/// [`PostDatabaseCredentialsResetPassword`] for the certificate, which
/// answers no data: read the new one with [`GetDatabaseCertificate`].
pub(crate) struct PostDatabaseCredentialsResetCertificate<'a> {
    pub database_id: &'a str,
}

impl Endpoint for PostDatabaseCredentialsResetCertificate<'_> {
    type Data = NoData;
    type Error = PostDatabaseCredentialsResetError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/databases/{database_id}/credentials/reset";

    fn path(&self) -> String {
        format!("/databases/{}/credentials/reset", self.database_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "reset": CredentialType::Certificate.as_str() }))
    }
}
