use reqwest::Method;

use crate::{
    errors::{GetUsersMeError, GetUsersSnapshotsError},
    http::endpoints::Endpoint,
    types::{AccountInfo, Snapshot, SnapshotScope},
};

#[cfg(feature = "__test-utils")]
use crate::EndpointSpec;

#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetUsersMe>()
}
#[cfg(feature = "__test-utils")]
inventory::submit! {
    EndpointSpec::of::<GetUsersSnapshots>()
}

pub(crate) struct GetUsersMe;

impl Endpoint for GetUsersMe {
    type Data = AccountInfo;
    type Error = GetUsersMeError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/users/me";

    fn path(&self) -> String {
        "/users/me".to_owned()
    }
}

pub(crate) struct GetUsersSnapshots {
    pub scope: Option<SnapshotScope>,
}

impl Endpoint for GetUsersSnapshots {
    type Data = Vec<Snapshot>;
    type Error = GetUsersSnapshotsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/users/snapshots";

    fn path(&self) -> String {
        "/users/snapshots".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        self.scope
            .map(|scope| ("scope", scope.as_str().to_owned()))
            .into_iter()
            .collect()
    }
}
