pub mod applications;
pub mod databases;
pub mod members;

use super::Endpoint;
use reqwest::Method;
use serde_json::json;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "patch",
    path: "/workspaces",
    domain: "WorkspaceErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::WorkspaceErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "post",
    path: "/workspaces",
    domain: "WorkspaceErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::WorkspaceErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "get",
    path: "/workspaces",
    domain: "WorkspaceErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::WorkspaceErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "delete",
    path: "/workspaces",
    domain: "WorkspaceErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::WorkspaceErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "get",
    path: "/workspaces/{workspace_id}",
    domain: "WorkspaceErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::WorkspaceErrorCode>,
    }
}

#[cfg(feature = "__test-utils")]
inventory::submit! {
    crate::EndpointSpec {
    method: "delete",
    path: "/workspaces/leave",
    domain: "WorkspaceErrorCode",
    known_code: crate::errors::code_is_known::<crate::errors::WorkspaceErrorCode>,
    }
}

impl Endpoint {
    pub(crate) fn create_workspace() -> Endpoint {
        Self::builder("/workspaces", Method::POST).build()
    }

    pub(crate) fn update_workspace() -> Endpoint {
        Self::builder("/workspaces", Method::PATCH).build()
    }

    pub(crate) fn delete_workspace(workspace_id: &str) -> Endpoint {
        Self::builder("/workspaces", Method::DELETE)
            .json(json!({ "workspaceId": workspace_id }))
            .build()
    }

    pub(crate) fn get_workspace(workspace_id: &str) -> Endpoint {
        Self::builder("/workspaces/{workspace_id}", Method::GET)
            .param("workspace_id", workspace_id)
            .build()
    }

    pub(crate) fn leave_workspace(workspace_id: &str) -> Endpoint {
        Self::builder("/workspaces/leave", Method::DELETE)
            .json(json!({ "workspaceId": workspace_id }))
            .build()
    }

    pub(crate) fn list_workspaces() -> Endpoint {
        Self::builder("/workspaces", Method::GET).build()
    }
}
