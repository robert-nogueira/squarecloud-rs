use crate::{
    http::{
        endpoints::databases::snapshots::{
            GetDatabaseSnapshots, GetDatabaseSnapshotsRestore,
            PostDatabaseSnapshots, PostDatabaseSnapshotsRestore,
        },
        errors::{
            ApiError, GetDatabaseSnapshotsError,
            GetDatabaseSnapshotsRestoreError, PostDatabaseSnapshotsError,
            PostDatabaseSnapshotsRestoreError,
        },
    },
    types::{RestoreStatus, Snapshot, SnapshotReference},
};

use super::DatabaseResource;

impl DatabaseResource {
    /// Returns all snapshots taken of this database.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn list_snapshots(
        &self,
    ) -> Result<Vec<Snapshot>, ApiError<GetDatabaseSnapshotsError>> {
        self.client
            .send(GetDatabaseSnapshots {
                database_id: &self.id,
            })
            .await
    }

    /// Takes a new snapshot of the database and returns a reference to it.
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
    ) -> Result<SnapshotReference, ApiError<PostDatabaseSnapshotsError>> {
        self.client
            .send(PostDatabaseSnapshots {
                database_id: &self.id,
            })
            .await
    }

    /// Restores the database to the state captured in the specified snapshot.
    ///
    /// Use [`Snapshot::name`](crate::types::Snapshot::name) as `snapshot_id`
    /// and [`Snapshot::version_id`](field@crate::types::Snapshot::version_id)
    /// as `version_id`, both from a value returned by
    /// [`list_snapshots`](DatabaseResource::list_snapshots). Returns
    /// `Ok(true)` when the restore has finished.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the snapshot or version is not
    /// found.
    ///
    /// A large snapshot can outlive the API's ~90 s response deadline. The
    /// restore then keeps running in the background and this method returns
    /// [`PostDatabaseSnapshotsRestoreError::SnapshotRestoreProcessing`], which
    /// is not a failure: follow it with
    /// [`restore_status`](DatabaseResource::restore_status) instead of calling
    /// this again.
    pub async fn restore_snapshot(
        &self,
        snapshot_id: String,
        version_id: String,
    ) -> Result<bool, ApiError<PostDatabaseSnapshotsRestoreError>> {
        self.client
            .send(PostDatabaseSnapshotsRestore {
                database_id: &self.id,
                snapshot_id: &snapshot_id,
                version_id: &version_id,
            })
            .await
            .map(|_| true)
    }

    /// Returns the state of the last snapshot restore on this resource.
    ///
    /// Use it to follow a restore that
    /// [`restore_snapshot`](DatabaseResource::restore_snapshot) reported as
    /// [`PostDatabaseSnapshotsRestoreError::SnapshotRestoreProcessing`].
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
    ) -> Result<RestoreStatus, ApiError<GetDatabaseSnapshotsRestoreError>>
    {
        self.client
            .send(GetDatabaseSnapshotsRestore {
                database_id: &self.id,
            })
            .await
    }
}
