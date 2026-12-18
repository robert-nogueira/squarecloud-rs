use std::borrow::Cow;

use serde::Deserialize;
use serde_json::{Map, Value, json};

use reqwest::multipart::{Form, Part};

use crate::{
    Endpoint,
    http::{
        ApiResponse, Client, NoData,
        errors::{ApiError, BlobErrorCode},
    },
    types::{
        BlobCopied, BlobCopy, BlobDeleteResult, BlobDownloadLink,
        BlobDownloadOptions, BlobListOptions, BlobObject, BlobObjectInfo,
        BlobObjectList, BlobStats, BlobUpdate, BlobUpdateResult,
        BlobUploadOptions,
    },
};

/// A handle to the SquareCloud Blob Storage API.
///
/// Obtain a `BlobResource` by calling [`Client::blob`].
pub struct BlobResource {
    pub(crate) client: Client,
}

impl BlobResource {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// Uploads an object to blob storage. Same as
    /// [`upload_with`](Self::upload_with), with the older options.
    ///
    /// # Errors
    ///
    /// As [`upload_with`](Self::upload_with).
    #[deprecated(
        since = "0.6.2",
        note = "use `upload_with` and `BlobUploadOptions`"
    )]
    #[allow(deprecated)]
    pub async fn upload(
        &self,
        name: &str,
        file_name: &str,
        bytes: impl Into<Cow<'static, [u8]>>,
        options: crate::types::UploadOptions,
    ) -> Result<BlobObject, ApiError<BlobErrorCode>> {
        self.upload_with(name, file_name, bytes, options.into())
            .await
    }

    /// Uploads an object of 512 bytes to 100 MB. Larger files, up to
    /// 10 GiB, go through a chunked upload.
    ///
    /// - `name` is the object name, without extension: 1 to 128 letters,
    ///   digits, `_`, `.` and `-`, starting with a letter, digit or `_`.
    /// - `file_name` is the file's real name with its extension (for example
    ///   `"logo.png"` or `"reads.fastq.gz"`). The API takes the stored
    ///   extension from it and derives the served `Content-Type` from that
    ///   extension. A path is reduced to its last component.
    /// - `bytes` is the raw file content.
    /// - `options` sets the prefix, visibility, expiry, caching and the
    ///   rest; [`BlobUploadOptions::new`] leaves them to the account's rule
    ///   for the prefix.
    ///
    /// Returns the [`BlobObject`] descriptor. Its `url` is `None` when the
    /// object is private.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error (e.g.
    /// [`BlobErrorCode::InvalidObjectName`] or
    /// [`BlobErrorCode::BlockedFileType`] for executables).
    pub async fn upload_with(
        &self,
        name: &str,
        file_name: &str,
        bytes: impl Into<Cow<'static, [u8]>>,
        options: BlobUploadOptions,
    ) -> Result<BlobObject, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_upload(name, &options);
        let form = Form::new().part(
            "file",
            Part::bytes(bytes).file_name(base_name(file_name).to_string()),
        );
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .multipart(form)
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Lists objects stored in blob storage.
    ///
    /// - `prefix` filters results to objects whose key starts with the given
    ///   string (e.g. `"images/"`).
    /// - `continuation_token` resumes pagination from where a previous call
    ///   left off.
    ///
    /// Returns a [`BlobObjectList`] containing the objects and an optional
    /// token for the next page.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn list(
        &self,
        prefix: Option<&str>,
        continuation_token: Option<&str>,
    ) -> Result<BlobObjectList, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_list(prefix, continuation_token);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Deletes a stored object by its key or ID.
    ///
    /// Returns `Ok(true)` when the object was successfully deleted.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Service`] with [`BlobErrorCode::ObjectNotFound`] if
    /// the key does not exist, or [`ApiError::Transport`] if the request fails
    /// or the reply does not decode.
    pub async fn delete(
        &self,
        object: &str,
    ) -> Result<bool, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_delete(object);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client
            .execute_request::<NoData>(request)
            .await?
            .into_bool_result()
    }

    /// Lists one page of objects with the filters in `options`; see
    /// [`BlobListOptions`].
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error (e.g.
    /// [`BlobErrorCode::InvalidContinuationToken`]: start again without a
    /// cursor).
    pub async fn list_with(
        &self,
        options: BlobListOptions,
    ) -> Result<BlobObjectList, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_list_with(&options);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Deletes up to 100 objects in one request; a repeated id counts once.
    ///
    /// One missing object does not fail the rest: the result says which
    /// were deleted, which did not exist and which failed (retry those).
    /// With a single id the API answers like [`delete`](Self::delete); the
    /// result is filled the same way.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if an id is malformed or not
    /// yours ([`BlobErrorCode::InvalidObject`], before anything is deleted)
    /// or there are more than 100 ([`BlobErrorCode::TooManyObjects`]).
    pub async fn delete_many(
        &self,
        objects: &[&str],
    ) -> Result<BlobDeleteResult, ApiError<BlobErrorCode>> {
        // The API counts a repeated id once, so a list that repeats one id
        // gets the single-id answer.
        let mut unique: Vec<&str> = Vec::with_capacity(objects.len());
        for id in objects {
            if !unique.contains(id) {
                unique.push(id);
            }
        }
        let objects = unique.as_slice();
        let endpoint = Endpoint::blob_delete_many(objects);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        let response: ApiResponse<Option<BlobDeleteResult>> =
            self.client.execute_request(request).await?;
        match (response.into_result_t(), objects) {
            (Ok(Some(result)), _) => Ok(result),
            (Ok(None), _) => Ok(BlobDeleteResult {
                deleted: objects.iter().map(|id| id.to_string()).collect(),
                ..Default::default()
            }),
            (
                Err(ApiError::Service {
                    code: BlobErrorCode::ObjectNotFound,
                }),
                [only],
            ) => Ok(BlobDeleteResult {
                not_found: vec![only.to_string()],
                ..Default::default()
            }),
            (Err(e), _) => Err(e),
        }
    }

    /// Returns everything Blob Storage knows about one object, without
    /// downloading it.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with
    /// [`BlobErrorCode::ObjectNotFound`] when it does not exist.
    pub async fn info(
        &self,
        object: &str,
    ) -> Result<BlobObjectInfo, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_info(object);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Applies `update` to up to 50 objects, without uploading them again.
    ///
    /// Returns one result per object, in the order sent: a failure on one
    /// object does not stop the others. Changing the visibility or the
    /// expiry changes the object's id; store the new
    /// [`id`](BlobUpdateResult::id).
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] if the request as a whole is
    /// refused: an invalid id or value,
    /// [`BlobErrorCode::NothingToUpdate`] or
    /// [`BlobErrorCode::TooManyObjects`].
    pub async fn update(
        &self,
        objects: &[&str],
        update: BlobUpdate,
    ) -> Result<Vec<BlobUpdateResult>, ApiError<BlobErrorCode>> {
        #[derive(Deserialize)]
        struct Results {
            results: Vec<BlobUpdateResult>,
        }
        let mut body = Map::new();
        match objects {
            [only] => body.insert("object".into(), (*only).into()),
            _ => body.insert("objects".into(), json!(objects)),
        };
        if let Some(private) = update.private {
            body.insert("private".into(), private.into());
        }
        if let Some(expiry) = update.expiry {
            body.insert("expire".into(), json!(expiry.map(|e| e.to_query())));
        }
        if let Some(cache) = update.cache_control {
            body.insert("cache_control".into(), json!(cache));
        }
        if let Some(disposition) = update.disposition {
            body.insert("disposition".into(), json!(disposition));
        }
        if let Some(metadata) = update.metadata {
            body.insert("metadata".into(), json!(metadata));
        }
        let endpoint = Endpoint::blob_update(Value::Object(body));
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        let response: ApiResponse<Results> =
            self.client.execute_request(request).await?;
        Ok(response.into_result_t()?.results)
    }

    /// Copies `source` on the server, without downloading it. With
    /// [`BlobCopy::move_source`] the source is removed afterwards, which is
    /// how an object is renamed or moved. A copy counts against the storage
    /// quota; a move does not.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with, for example,
    /// [`BlobErrorCode::ObjectNotFound`],
    /// [`BlobErrorCode::ObjectAlreadyExists`] or
    /// [`BlobErrorCode::SameObject`].
    pub async fn copy(
        &self,
        source: &str,
        to: BlobCopy,
    ) -> Result<BlobCopied, ApiError<BlobErrorCode>> {
        let mut destination = Map::new();
        destination.insert("name".into(), to.name.into());
        if let Some(prefix) = to.prefix {
            destination.insert("prefix".into(), prefix.into());
        }
        if let Some(private) = to.private {
            destination.insert("private".into(), private.into());
        }
        if let Some(expiry) = to.expiry {
            destination
                .insert("expire".into(), json!(expiry.map(|e| e.to_query())));
        }
        if let Some(on) = to.security_hash {
            destination.insert("security_hash".into(), on.into());
        }
        let mut body = json!({
            "source": source,
            "destination": destination,
        });
        if to.move_source {
            body["move"] = true.into();
        }
        if to.overwrite {
            body["overwrite"] = true.into();
        }
        let endpoint = Endpoint::blob_copy(body);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Returns a link to read `object`: a temporary link (60 seconds to 24
    /// hours, one hour by default) for a private object, or the public URL
    /// for a public one.
    ///
    /// A temporary link works without credentials and cannot be revoked by
    /// itself. It stops working when it expires, when the object is
    /// deleted, moved or changes visibility, and when the API key that
    /// created it is regenerated or revoked.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with, for example,
    /// [`BlobErrorCode::ObjectNotFound`] or
    /// [`BlobErrorCode::InvalidDownloadExpires`].
    pub async fn download_url(
        &self,
        object: &str,
        options: BlobDownloadOptions,
    ) -> Result<BlobDownloadLink, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_download(object, &options);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Returns usage, plan, and billing statistics for the blob storage
    /// account.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn stats(&self) -> Result<BlobStats, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_stats();
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }
}

/// The last component of `file_name`, so a path such as
/// `"./images/logo.png"` is sent as `"logo.png"`.
pub(super) fn base_name(file_name: &str) -> &str {
    std::path::Path::new(file_name)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(file_name)
}

#[cfg(test)]
mod tests {
    use super::base_name;

    #[test]
    fn base_name_strips_directories() {
        assert_eq!(base_name("./images/logo.png"), "logo.png");
        assert_eq!(base_name("logo.png"), "logo.png");
        assert_eq!(base_name("reads.fastq.gz"), "reads.fastq.gz");
    }

    #[test]
    fn base_name_keeps_input_without_a_final_component() {
        assert_eq!(base_name(".."), "..");
    }
}
