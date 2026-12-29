use std::collections::HashMap;

use reqwest::Method;
use serde_json::json;

use crate::{
    errors::{
        DeleteAppEnvsError, GetAppEnvsError, PostAppEnvsError, PutAppEnvsError,
    },
    http::endpoints::{Body, Endpoint},
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppEnvs<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppEnvs<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PutAppEnvs<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteAppEnvs<'static>>()
}

pub(crate) struct GetAppEnvs<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppEnvs<'_> {
    type Data = HashMap<String, String>;
    type Error = GetAppEnvsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/envs";

    fn path(&self) -> String {
        format!("/apps/{}/envs", self.app_id)
    }
}

/// Adds or updates variables, keeping the keys `envs` leaves out.
pub(crate) struct PostAppEnvs<'a> {
    pub app_id: &'a str,
    pub envs: &'a HashMap<String, String>,
}

impl Endpoint for PostAppEnvs<'_> {
    type Data = HashMap<String, String>;
    type Error = PostAppEnvsError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/envs";

    fn path(&self) -> String {
        format!("/apps/{}/envs", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "envs": self.envs }))
    }
}

/// Replaces every variable with `envs`.
pub(crate) struct PutAppEnvs<'a> {
    pub app_id: &'a str,
    pub envs: &'a HashMap<String, String>,
}

impl Endpoint for PutAppEnvs<'_> {
    type Data = HashMap<String, String>;
    type Error = PutAppEnvsError;
    const METHOD: Method = Method::PUT;
    const PATH: &'static str = "/apps/{app_id}/envs";

    fn path(&self) -> String {
        format!("/apps/{}/envs", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "envs": self.envs }))
    }
}

/// Deletes the variables whose keys are in `keys`.
pub(crate) struct DeleteAppEnvs<'a> {
    pub app_id: &'a str,
    pub keys: &'a [String],
}

impl Endpoint for DeleteAppEnvs<'_> {
    type Data = HashMap<String, String>;
    type Error = DeleteAppEnvsError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/apps/{app_id}/envs";

    fn path(&self) -> String {
        format!("/apps/{}/envs", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "envs": self.keys }))
    }
}
