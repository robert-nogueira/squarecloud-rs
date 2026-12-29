use crate::{
    http::{
        endpoints::apps::snapshots::{
            GetAppSnapshots, GetAppSnapshotsRestore, PostAppSnapshots,
            PostAppSnapshotsRestore,
        },
        errors::{
            ApiError, GetAppSnapshotsError, GetAppSnapshotsRestoreError,
            PostAppSnapshotsError, PostAppSnapshotsRestoreError,
        },
    },
    types::{RestoreStatus, Snapshot, SnapshotReference},
};

use super::AppResource;

impl AppResource {
    /// Returns all snapshots that have been taken of this application.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn list_snapshots(
        &self,
    ) -> Result<Vec<Snapshot>, ApiError<GetAppSnapshotsError>> {
        self.client.send(GetAppSnapshots { app_id: &self.id }).await
    }

    /// Triggers a new snapshot of the application's current state.
    ///
    /// Returns a [`SnapshotReference`] containing the download URL and signed
    /// key for the snapshot archive.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn create_snapshot(
        &self,
    ) -> Result<SnapshotReference, ApiError<PostAppSnapshotsError>> {
        self.client
            .send(PostAppSnapshots { app_id: &self.id })
            .await
    }

    /// Restores the application to a previously saved snapshot.
    ///
    /// Use [`Snapshot::name`](crate::types::Snapshot::name) as `snapshot_id`
    /// and [`Snapshot::version_id`](field@crate::types::Snapshot::version_id)
    /// as `version_id`, both from a value returned by
    /// [`list_snapshots`](AppResource::list_snapshots). Returns `Ok(true)`
    /// when the restore has finished.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the snapshot or version is not
    /// found.
    ///
    /// A large snapshot can outlive the API's ~90 s response deadline. The
    /// restore then keeps running in the background and this method returns
    /// [`PostAppSnapshotsRestoreError::SnapshotRestoreProcessing`], which is
    /// not a failure: follow it with
    /// [`restore_status`](AppResource::restore_status) instead of calling this
    /// again.
    pub async fn restore_snapshot(
        &self,
        snapshot_id: String,
        version_id: String,
    ) -> Result<bool, ApiError<PostAppSnapshotsRestoreError>> {
        self.client
            .send(PostAppSnapshotsRestore {
                app_id: &self.id,
                snapshot_id: &snapshot_id,
                version_id: &version_id,
            })
            .await
            .map(|_| true)
    }

    /// Returns the state of the last snapshot restore on this resource.
    ///
    /// Use it to follow a restore that
    /// [`restore_snapshot`](AppResource::restore_snapshot) reported as
    /// [`PostAppSnapshotsRestoreError::SnapshotRestoreProcessing`].
    ///
    /// In our tests a `success` state did not free the resource right away:
    /// for about two more minutes, actions such as delete kept answering
    /// `RESTORE_IN_PROGRESS`. The API does not document this.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn restore_status(
        &self,
    ) -> Result<RestoreStatus, ApiError<GetAppSnapshotsRestoreError>> {
        self.client
            .send(GetAppSnapshotsRestore { app_id: &self.id })
            .await
    }
}
