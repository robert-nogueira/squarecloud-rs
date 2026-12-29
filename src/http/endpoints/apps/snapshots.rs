use reqwest::Method;
use serde_json::json;

use crate::{
    errors::{
        GetAppSnapshotsError, GetAppSnapshotsRestoreError,
        PostAppSnapshotsError, PostAppSnapshotsRestoreError,
    },
    http::{
        NoData,
        endpoints::{Body, Endpoint},
    },
    types::{RestoreStatus, Snapshot, SnapshotReference},
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppSnapshots<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppSnapshots<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostAppSnapshotsRestore<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetAppSnapshotsRestore<'static>>()
}

pub(crate) struct GetAppSnapshots<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppSnapshots<'_> {
    type Data = Vec<Snapshot>;
    type Error = GetAppSnapshotsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/snapshots";

    fn path(&self) -> String {
        format!("/apps/{}/snapshots", self.app_id)
    }
}

pub(crate) struct PostAppSnapshots<'a> {
    pub app_id: &'a str,
}

impl Endpoint for PostAppSnapshots<'_> {
    type Data = SnapshotReference;
    type Error = PostAppSnapshotsError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/snapshots";

    fn path(&self) -> String {
        format!("/apps/{}/snapshots", self.app_id)
    }
}

pub(crate) struct PostAppSnapshotsRestore<'a> {
    pub app_id: &'a str,
    pub snapshot_id: &'a str,
    pub version_id: &'a str,
}

impl Endpoint for PostAppSnapshotsRestore<'_> {
    type Data = NoData;
    type Error = PostAppSnapshotsRestoreError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/apps/{app_id}/snapshots/restore";

    fn path(&self) -> String {
        format!("/apps/{}/snapshots/restore", self.app_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({
            "snapshotId": self.snapshot_id,
            "versionId": self.version_id,
        }))
    }
}

pub(crate) struct GetAppSnapshotsRestore<'a> {
    pub app_id: &'a str,
}

impl Endpoint for GetAppSnapshotsRestore<'_> {
    type Data = RestoreStatus;
    type Error = GetAppSnapshotsRestoreError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/apps/{app_id}/snapshots/restore";

    fn path(&self) -> String {
        format!("/apps/{}/snapshots/restore", self.app_id)
    }
}
