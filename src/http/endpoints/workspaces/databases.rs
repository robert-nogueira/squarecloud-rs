use super::Endpoint;
use reqwest::Method;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "post",
    path: "/workspaces/databases",
    domain: "WorkspaceErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::WorkspaceErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "delete",
    path: "/workspaces/databases",
    domain: "WorkspaceErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::WorkspaceErrorCode>,
    }
}

impl Endpoint {
    pub(crate) fn workspace_add_database() -> Endpoint {
        Self::builder("/workspaces/databases", Method::POST).build()
    }

    pub(crate) fn workspace_remove_database() -> Endpoint {
        Self::builder("/workspaces/databases", Method::DELETE).build()
    }
}
