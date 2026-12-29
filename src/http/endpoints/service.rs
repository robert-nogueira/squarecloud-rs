use reqwest::Method;

use crate::{
    errors::ServiceStatusErrorCode, http::endpoints::Endpoint,
    types::ServiceStatus,
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetServiceStatus>()
}

/// Answers the status itself, outside the standard envelope; read
/// through [`Client::execute`](crate::Client).
pub(crate) struct GetServiceStatus;

impl Endpoint for GetServiceStatus {
    type Data = ServiceStatus;
    type Error = ServiceStatusErrorCode;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/service/status";

    fn path(&self) -> String {
        "/service/status".to_owned()
    }
}
