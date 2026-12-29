use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::Method;
use serde_json::json;

use crate::{
    errors::{
        DeleteAppFileError, GetAppFileContentError, GetAppFilesError,
        PatchAppFileError, PutAppFileError,
    },
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
    types::{FileContent, FileInfo},
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppFileContent<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppFiles<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PutAppFile<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PatchAppFile<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<DeleteAppFile<'static>>()
}

/// Reads the file base64-encoded, so binary content survives.
pub(crate) struct GetAppFileContent<'a> {
    pub app_id: &'a str,
    pub path: &'a str,
}

impl Endpoint for GetAppFileContent<'_> {
    type Data = FileContent;
    type Error = GetAppFileContentError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/files/content";

    fn path(&self) -> String {
        format!("/apps/{}/files/content", self.app_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        vec![
            ("path", self.path.to_owned()),
            ("encoding", "base64".to_owned()),
        ]
    }
}

pub(crate) struct GetAppFiles<'a> {
    pub app_id: &'a str,
    pub path: &'a str,
}

impl Endpoint for GetAppFiles<'_> {
    type Data = Vec<FileInfo>;
    type Error = GetAppFilesError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/files";

    fn path(&self) -> String {
        format!("/apps/{}/files", self.app_id)
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        vec![("path", self.path.to_owned())]
    }
}

/// What [`PutAppFile`] writes: text as is, bytes base64-encoded.
pub(crate) enum FileWrite<'a> {
    Text(&'a str),
    Bytes(&'a [u8]),
}

pub(crate) struct PutAppFile<'a> {
    pub app_id: &'a str,
    pub path: &'a str,
    pub content: FileWrite<'a>,
}

impl Endpoint for PutAppFile<'_> {
    type Data = NoData;
    type Error = PutAppFileError;
    const METHOD: Method = Method::PUT;
    const PATH: &'static str = "/apps/{app_id}/files";

    fn path(&self) -> String {
        format!("/apps/{}/files", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(match self.content {
            FileWrite::Text(content) => json!({
                "path": self.path,
                "content": content,
            }),
            FileWrite::Bytes(content) => json!({
                "path": self.path,
                "content": STANDARD.encode(content),
                "encoding": "base64",
            }),
        })
    }
}

/// Moves the file at `path` to `to`.
pub(crate) struct PatchAppFile<'a> {
    pub app_id: &'a str,
    pub path: &'a str,
    pub to: &'a str,
}

impl Endpoint for PatchAppFile<'_> {
    type Data = NoData;
    type Error = PatchAppFileError;
    const METHOD: Method = Method::PATCH;
    const PATH: &'static str = "/apps/{app_id}/files";

    fn path(&self) -> String {
        format!("/apps/{}/files", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "path": self.path, "to": self.to }))
    }
}

pub(crate) struct DeleteAppFile<'a> {
    pub app_id: &'a str,
    pub path: &'a str,
}

impl Endpoint for DeleteAppFile<'_> {
    type Data = NoData;
    type Error = DeleteAppFileError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/apps/{app_id}/files";

    fn path(&self) -> String {
        format!("/apps/{}/files", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({ "path": self.path }))
    }
}
