use reqwest::Method;
use serde_json::json;

use crate::{
    errors::{
        GetDatabaseSnapshotsError, GetDatabaseSnapshotsRestoreError,
        PostDatabaseSnapshotsError, PostDatabaseSnapshotsRestoreError,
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
    EndpointSpec::of::<GetDatabaseSnapshots<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostDatabaseSnapshots<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<PostDatabaseSnapshotsRestore<'static>>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetDatabaseSnapshotsRestore<'static>>()
}

pub(crate) struct GetDatabaseSnapshots<'a> {
    pub database_id: &'a str,
}

impl Endpoint for GetDatabaseSnapshots<'_> {
    type Data = Vec<Snapshot>;
    type Error = GetDatabaseSnapshotsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/databases/{database_id}/snapshots";

    fn path(&self) -> String {
        format!("/databases/{}/snapshots", self.database_id)
    }
}

pub(crate) struct PostDatabaseSnapshots<'a> {
    pub database_id: &'a str,
}

impl Endpoint for PostDatabaseSnapshots<'_> {
    type Data = SnapshotReference;
    type Error = PostDatabaseSnapshotsError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/databases/{database_id}/snapshots";

    fn path(&self) -> String {
        format!("/databases/{}/snapshots", self.database_id)
    }
}

pub(crate) struct PostDatabaseSnapshotsRestore<'a> {
    pub database_id: &'a str,
    pub snapshot_id: &'a str,
    pub version_id: &'a str,
}

impl Endpoint for PostDatabaseSnapshotsRestore<'_> {
    type Data = NoData;
    type Error = PostDatabaseSnapshotsRestoreError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/databases/{database_id}/snapshots/restore";

    fn path(&self) -> String {
        format!("/databases/{}/snapshots/restore", self.database_id)
    }

    fn body(self) -> Body {
        Body::Json(json!({
            "snapshotId": self.snapshot_id,
            "versionId": self.version_id,
        }))
    }
}

pub(crate) struct GetDatabaseSnapshotsRestore<'a> {
    pub database_id: &'a str,
}

impl Endpoint for GetDatabaseSnapshotsRestore<'_> {
    type Data = RestoreStatus;
    type Error = GetDatabaseSnapshotsRestoreError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/databases/{database_id}/snapshots/restore";

    fn path(&self) -> String {
        format!("/databases/{}/snapshots/restore", self.database_id)
    }
}
