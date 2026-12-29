use crate::{
    http::{
        Client,
        endpoints::apps::files::{
            DeleteAppFile, FileWrite, GetAppFileContent, GetAppFiles,
            PatchAppFile, PutAppFile,
        },
        errors::{
            ApiError, DeleteAppFileError, GetAppFileContentError,
            GetAppFilesError, PatchAppFileError, PutAppFileError,
        },
    },
    types::{FileContent, FileInfo},
};

/// A handle to a file or directory in a SquareCloud application's filesystem.
///
/// Obtain a `FileResource` by calling [`AppResource::file`] with the desired
/// path. The path stored in [`FileResource::path`] is the default target for
/// [`write`](FileResource::write), [`write_bytes`](FileResource::write_bytes),
/// [`delete`](FileResource::delete), and [`move_to`](FileResource::move_to).
/// The [`read`](FileResource::read) and [`all_files`](FileResource::all_files)
/// methods accept an explicit path argument so that a single handle can be
/// used for broader operations.
///
/// [`AppResource::file`]: crate::resources::AppResource::file
pub struct FileResource {
    /// The file path this handle was created with.
    pub path: String,
    /// The ID of the application this file belongs to.
    pub app_id: String,
    pub(crate) client: Client,
}

impl FileResource {
    /// Creates a new `FileResource` scoped to `path` within the application
    /// identified by `app_id`.
    ///
    /// Prefer [`AppResource::file`](crate::resources::AppResource::file) over
    /// calling this directly.
    pub fn new(api: Client, path: &str, app_id: &str) -> Self {
        Self {
            client: api,
            app_id: app_id.to_string(),
            path: path.to_string(),
        }
    }

    /// Writes `content` to the file at the path stored in this handle.
    ///
    /// If the file does not exist it is created; if it exists it is
    /// overwritten. Returns `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn write(
        &self,
        content: &str,
    ) -> Result<bool, ApiError<PutAppFileError>> {
        self.client
            .send(PutAppFile {
                app_id: &self.app_id,
                path: &self.path,
                content: FileWrite::Text(content),
            })
            .await
            .map(|_| true)
    }

    /// Writes raw bytes to the file at the path stored in this handle,
    /// sent base64-encoded. Use it for binary files; an empty slice writes
    /// an empty file.
    ///
    /// If the file does not exist it is created; if it exists it is
    /// overwritten. Returns `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error. Writes are
    /// capped at 10 MB and answer [`PutAppFileError::PayloadTooLarge`] past
    /// it; base64 makes the request about a third larger than `content`, so a
    /// binary file close to the cap can be rejected. A rejection from a proxy
    /// in front of the API carries no API envelope and arrives as
    /// [`ApiError::Transport`].
    pub async fn write_bytes(
        &self,
        content: &[u8],
    ) -> Result<bool, ApiError<PutAppFileError>> {
        self.client
            .send(PutAppFile {
                app_id: &self.app_id,
                path: &self.path,
                content: FileWrite::Bytes(content),
            })
            .await
            .map(|_| true)
    }

    /// Reads the file at `path` within the application's filesystem.
    ///
    /// `path` does not need to match [`FileResource::path`]; any path within
    /// the same application is valid. Returns a [`FileContent`] whose `data`
    /// holds the raw bytes.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with
    /// [`GetAppFileContentError::FileNotFound`] if the file does not exist or
    /// [`GetAppFileContentError::FileTooLarge`] if it is larger than the 10 MB
    /// the file manager reads.
    pub async fn read(
        &self,
        path: &str,
    ) -> Result<FileContent, ApiError<GetAppFileContentError>> {
        self.client
            .send(GetAppFileContent {
                app_id: &self.app_id,
                path,
            })
            .await
    }

    /// Deletes the file at the path stored in this handle.
    ///
    /// Returns `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the file does not exist.
    pub async fn delete(&self) -> Result<bool, ApiError<DeleteAppFileError>> {
        self.client
            .send(DeleteAppFile {
                app_id: &self.app_id,
                path: &self.path,
            })
            .await
            .map(|_| true)
    }

    /// Moves (renames) the file from the path stored in this handle to
    /// `destination_path`.
    ///
    /// Returns `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the source does not exist or
    /// the destination is invalid.
    pub async fn move_to(
        &self,
        destination_path: &str,
    ) -> Result<bool, ApiError<PatchAppFileError>> {
        self.client
            .send(PatchAppFile {
                app_id: &self.app_id,
                path: &self.path,
                to: destination_path,
            })
            .await
            .map(|_| true)
    }

    /// Searches a slice of `FileResource` handles for one whose
    /// [`path`](FileResource::path) matches `path`.
    ///
    /// Returns `Some(&FileResource)` on the first match, or `None` if no
    /// handle has that path. This is a pure in-memory lookup; no network
    /// request is made.
    pub fn find_by_path<'a>(
        files: &'a [FileResource],
        path: &'a str,
    ) -> Option<&'a FileResource> {
        files.iter().find(|file| file.path == path)
    }

    /// Lists all files and directories under `path` in the application's
    /// filesystem.
    ///
    /// `path` does not need to match [`FileResource::path`]; any directory
    /// within the same application is valid.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if `path` is not a directory
    /// (with [`GetAppFilesError::FileNotFound`] if it does not exist).
    pub async fn all_files(
        &self,
        path: &str,
    ) -> Result<Vec<FileInfo>, ApiError<GetAppFilesError>> {
        self.client
            .send(GetAppFiles {
                app_id: &self.app_id,
                path,
            })
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::FileResource;
    use crate::http::Client;

    fn make_file(path: &str) -> FileResource {
        FileResource {
            path: path.to_string(),
            app_id: "app-123".to_string(),
            client: Client::new("test"),
        }
    }

    #[test]
    fn find_by_path_returns_match() {
        let files =
            vec![make_file("/app/main.py"), make_file("/app/config.json")];
        let found = FileResource::find_by_path(&files, "/app/main.py");
        assert!(found.is_some());
        assert_eq!(found.unwrap().path, "/app/main.py");
    }

    #[test]
    fn find_by_path_returns_none_when_missing() {
        let files = vec![make_file("/app/main.py")];
        assert!(FileResource::find_by_path(&files, "/app/other.py").is_none());
    }
}
