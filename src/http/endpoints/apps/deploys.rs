use super::Endpoint;
use reqwest::Method;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "get",
    path: "/apps/{app_id}/deployments",
    domain: "DeployErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::DeployErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "get",
    path: "/apps/{app_id}/deployments/current",
    domain: "DeployErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::DeployErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "post",
    path: "/apps/{app_id}/deploy/webhook",
    domain: "DeployErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::DeployErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "post",
    path: "/apps/{app_id}/deploy/github-app",
    domain: "DeployErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::DeployErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "delete",
    path: "/apps/{app_id}/deploy/github-app",
    domain: "DeployErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::DeployErrorCode>,
    }
}

impl Endpoint {
    pub(crate) fn list_app_deploys(app_id: &str) -> Endpoint {
        Self::builder("/apps/{app_id}/deployments", Method::GET)
            .param("app_id", app_id)
            .build()
    }

    pub(crate) fn get_current_app_deploy(app_id: &str) -> Endpoint {
        Self::builder("/apps/{app_id}/deployments/current", Method::GET)
            .param("app_id", app_id)
            .build()
    }

    pub(crate) fn set_webhook_integration(app_id: &str) -> Endpoint {
        Self::builder("/apps/{app_id}/deploy/webhook", Method::POST)
            .param("app_id", app_id)
            .build()
    }

    pub(crate) fn link_github_app(app_id: &str) -> Endpoint {
        Self::builder("/apps/{app_id}/deploy/github-app", Method::POST)
            .param("app_id", app_id)
            .build()
    }

    pub(crate) fn unlink_github_app(app_id: &str) -> Endpoint {
        Self::builder("/apps/{app_id}/deploy/github-app", Method::DELETE)
            .param("app_id", app_id)
            .build()
    }
}
