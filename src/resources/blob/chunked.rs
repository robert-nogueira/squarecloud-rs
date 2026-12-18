use std::borrow::Cow;

use jiff::{SignedDuration, Timestamp};
use reqwest::{Body, header::CONTENT_TYPE};
use serde::Deserialize;

use crate::{
    Endpoint,
    http::{
        ApiResponse, NoData,
        errors::{ApiError, BlobErrorCode},
    },
    types::{
        BlobChunkLimits, BlobChunkPart, BlobChunkedStatus, BlobChunkedUpload,
        BlobCompletedUpload, BlobOpenUpload, BlobRetry, BlobUploadOptions,
    },
};

use super::BlobResource;

/// How far the server clock may run behind ours when telling this
/// upload's object from an older one under the same id.
const CLOCK_SKEW: SignedDuration = SignedDuration::from_mins(5);

/// What the object of a finished `upload_large` should look like.
#[derive(Clone, Copy)]
struct Expected {
    size: u64,
    parts: u32,
    since: Timestamp,
}

/// The smallest object a chunked upload accepts.
const MIN_OBJECT: usize = 512;

/// The part size `upload_large` aims for: 16 MiB, which the API suggests.
const PREFERRED_PART: u64 = 16 * 1024 * 1024;

/// The part size for an object of `len` bytes: [`PREFERRED_PART`] within
/// the upload's limits, grown when the object would need more than
/// `max_parts` parts.
fn part_size(len: u64, limits: BlobChunkLimits) -> u64 {
    let fits = len.div_ceil(u64::from(limits.max_parts.max(1)));
    PREFERRED_PART
        .max(limits.min_size)
        .max(fits)
        .min(limits.max_size)
        .max(1)
}

impl BlobResource {
    /// Opens a chunked upload, for objects above the 100 MB of
    /// [`upload_with`](Self::upload_with), up to 10 GiB.
    ///
    /// `name` and `options` work as in `upload_with`; `file_name` gives the
    /// stored extension, since the parts carry no file name. Then send the
    /// parts with [`upload_part`](Self::upload_part) and finish with
    /// [`complete_chunked`](Self::complete_chunked), or cancel with
    /// [`abort_chunked`](Self::abort_chunked).
    /// [`upload_large`](Self::upload_large) does all of it.
    ///
    /// An account has at most 32 open uploads, counting those opened
    /// through the S3 gateway.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error, such as
    /// [`BlobErrorCode::TooManyOpenUploads`] or
    /// [`BlobErrorCode::StorageQuotaExceeded`].
    pub async fn start_chunked(
        &self,
        name: &str,
        file_name: &str,
        options: BlobUploadOptions,
    ) -> Result<BlobChunkedUpload, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_chunked_init(
            name,
            super::resource::base_name(file_name),
            &options,
        );
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Sends part number `part` (1 to 2048) of an open upload.
    ///
    /// Every part but the last needs from
    /// [`min_size`](BlobChunkLimits::min_size) to
    /// [`max_size`](BlobChunkLimits::max_size) bytes (5 MB to 32 MB). Parts
    /// may go in any order, and sending a part again replaces it, so a
    /// failed part can simply be retried. At most 6 parts can be in flight
    /// per account.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error, such as
    /// [`BlobErrorCode::UploadNotFound`] or
    /// [`BlobErrorCode::TooManyConcurrentChunks`].
    pub async fn upload_part(
        &self,
        upload: &str,
        part: u32,
        bytes: impl Into<Cow<'static, [u8]>>,
    ) -> Result<BlobChunkPart, ApiError<BlobErrorCode>> {
        let body = match bytes.into() {
            Cow::Borrowed(slice) => Body::from(slice),
            Cow::Owned(vec) => Body::from(vec),
        };
        let endpoint = Endpoint::blob_chunked_part(upload, part);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .header(CONTENT_TYPE, "application/octet-stream")
            .body(body)
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Returns the parts of an open upload already stored, to resume it by
    /// sending only the missing ones.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with
    /// [`BlobErrorCode::UploadNotFound`] when the upload was completed,
    /// aborted or expired.
    pub async fn chunked_status(
        &self,
        upload: &str,
    ) -> Result<BlobChunkedStatus, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_chunked_status(upload);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Assembles the parts sent into the final object, which then counts
    /// toward the storage quota.
    ///
    /// On a refusal for the plan, the quota or unavailable storage the
    /// upload stays open: fix the cause and complete again. An object under
    /// 512 bytes or over its limit aborts the upload.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error, such as
    /// [`BlobErrorCode::NoChunksUploaded`],
    /// [`BlobErrorCode::ChunkTooSmall`] or
    /// [`BlobErrorCode::StorageQuotaExceeded`].
    pub async fn complete_chunked(
        &self,
        upload: &str,
    ) -> Result<BlobCompletedUpload, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_chunked_complete(upload);
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        self.client.execute_request(request).await?.into_result_t()
    }

    /// Cancels an open upload and discards its parts. Aborting an upload
    /// already completed, aborted or expired also succeeds. Returns
    /// `Ok(true)` on success.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] with
    /// [`BlobErrorCode::InvalidUploadToken`] when the token is malformed or
    /// not yours.
    pub async fn abort_chunked(
        &self,
        upload: &str,
    ) -> Result<bool, ApiError<BlobErrorCode>> {
        let endpoint = Endpoint::blob_chunked_abort(upload);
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

    /// Lists the account's open chunked uploads, with the token to resume or
    /// abort each, including those started through the S3 gateway.
    ///
    /// # Errors
    ///
    /// Returns [`ApiError::Transport`] if the request fails or the reply does
    /// not decode, or [`ApiError::Service`] on an API-level error.
    pub async fn open_uploads(
        &self,
    ) -> Result<Vec<BlobOpenUpload>, ApiError<BlobErrorCode>> {
        #[derive(Deserialize)]
        struct Open {
            uploads: Vec<BlobOpenUpload>,
        }
        let endpoint = Endpoint::blob_chunked_open();
        let request = endpoint
            .request_builder(
                &self.client.http_client,
                &self.client.blob_base_url,
            )
            .build()?;
        let response: ApiResponse<Open> =
            self.client.execute_request(request).await?;
        Ok(response.into_result_t()?.uploads)
    }

    /// Uploads `bytes` through a chunked upload: opens it, sends 16 MiB
    /// parts one at a time (larger when the object would need more parts
    /// than the upload allows) and completes it.
    ///
    /// `name`, `file_name` and `options` work as in
    /// [`start_chunked`](Self::start_chunked). A part or the completion that
    /// fails for a passing reason (a rate limit, storage briefly
    /// unavailable, [`BlobErrorCode::UploadFailed`], a network error) is
    /// retried as `retry` says; resending a part replaces it, so this is
    /// safe.
    ///
    /// When a part still fails, or `bytes` is over the upload's
    /// [`max_object_size`](BlobChunkLimits::max_object_size), the upload is
    /// aborted (the abort is retried too) so no part is left taking space;
    /// if even the abort fails, the upload is listed in
    /// [`open_uploads`](Self::open_uploads) until the API drops it. When the
    /// completion still
    /// fails, the upload is **kept open** with every part: find it in
    /// [`open_uploads`](Self::open_uploads) and call
    /// [`complete_chunked`](Self::complete_chunked) once the cause is fixed
    /// (an upload idle for 24 hours is aborted by the API). If the reply to
    /// the completion is lost but the object was stored (with the size of
    /// `bytes`, created after the upload was opened), it is returned as a
    /// success.
    ///
    /// # Errors
    ///
    /// Returns the last error of opening, sending a part or completing, as
    /// [`ApiError::Transport`], [`ApiError::Http`] or [`ApiError::Service`];
    /// [`BlobErrorCode::FileTooSmall`] without opening an upload when
    /// `bytes` has less than 512 bytes (use
    /// [`upload_with`](Self::upload_with) for those), and
    /// [`BlobErrorCode::FileTooLarge`] when it is over the limit.
    pub async fn upload_large(
        &self,
        name: &str,
        file_name: &str,
        bytes: &[u8],
        options: BlobUploadOptions,
        retry: BlobRetry,
    ) -> Result<BlobCompletedUpload, ApiError<BlobErrorCode>> {
        if bytes.len() < MIN_OBJECT {
            return Err(ApiError::Service {
                code: BlobErrorCode::FileTooSmall,
            });
        }
        let opened_at = Timestamp::now();
        let started = self.start_chunked(name, file_name, options).await?;
        let token = started.upload.as_str();
        let limits = started.chunk;
        if bytes.len() as u64 > limits.max_object_size {
            self.abort_quietly(token, retry).await;
            return Err(ApiError::Service {
                code: BlobErrorCode::FileTooLarge,
            });
        }
        let size = usize::try_from(part_size(bytes.len() as u64, limits))
            .unwrap_or(usize::MAX);
        let mut parts = 0;
        for (index, chunk) in bytes.chunks(size).enumerate() {
            let part = u32::try_from(index + 1).unwrap_or(u32::MAX);
            let sent = with_retry(retry, || {
                self.upload_part(token, part, chunk.to_vec())
            })
            .await;
            if let Err(e) = sent {
                self.abort_quietly(token, retry).await;
                return Err(e);
            }
            parts = part;
        }
        let expected = Expected {
            size: bytes.len() as u64,
            parts,
            since: opened_at - CLOCK_SKEW,
        };
        self.finish_chunked(&started, expected, retry).await
    }

    /// Aborts with retries, ignoring the outcome: the error worth returning
    /// is the one that led here.
    async fn abort_quietly(&self, upload: &str, retry: BlobRetry) {
        let _ = with_retry(retry, || self.abort_chunked(upload)).await;
    }

    /// Completes the upload, retrying passing failures. Any failure may
    /// have come after the object was assembled (a lost reply, a gateway
    /// error), so `UPLOAD_NOT_FOUND` on a retry, or from
    /// [`chunked_status`](Self::chunked_status) once retries run out, leads
    /// to reading the object back.
    async fn finish_chunked(
        &self,
        started: &BlobChunkedUpload,
        expected: Expected,
        retry: BlobRetry,
    ) -> Result<BlobCompletedUpload, ApiError<BlobErrorCode>> {
        let mut attempt = 0;
        loop {
            let e = match self.complete_chunked(&started.upload).await {
                Err(ApiError::Service {
                    code: BlobErrorCode::UploadNotFound,
                }) if attempt > 0 => {
                    return self.read_back(started, expected, retry).await;
                }
                Err(e) if passes(&e) => e,
                result => return result,
            };
            if attempt < retry.retries {
                tokio::time::sleep(retry.wait(attempt)).await;
                attempt += 1;
                continue;
            }
            let status =
                with_retry(retry, || self.chunked_status(&started.upload))
                    .await;
            if let Err(ApiError::Service {
                code: BlobErrorCode::UploadNotFound,
            }) = status
            {
                return self.read_back(started, expected, retry).await;
            }
            return Err(e);
        }
    }

    /// The object a completion stored, when its reply was lost. An object of
    /// another size, or created before the upload was opened, is an older
    /// one under the same id: the upload itself expired or was aborted.
    async fn read_back(
        &self,
        started: &BlobChunkedUpload,
        expected: Expected,
        retry: BlobRetry,
    ) -> Result<BlobCompletedUpload, ApiError<BlobErrorCode>> {
        let stored = match with_retry(retry, || self.info(&started.id)).await {
            Ok(stored)
                if stored.size == expected.size
                    && stored.created_at >= expected.since =>
            {
                stored
            }
            Ok(_)
            | Err(ApiError::Service {
                code: BlobErrorCode::ObjectNotFound,
            }) => {
                return Err(ApiError::Service {
                    code: BlobErrorCode::UploadNotFound,
                });
            }
            Err(e) => return Err(e),
        };
        Ok(BlobCompletedUpload {
            id: stored.id,
            private: stored.private,
            url: stored.url,
            expires_at: stored.expires_at,
            size: stored.size,
            parts: expected.parts,
        })
    }
}

/// Runs `step` until it succeeds, fails for a reason [`passes`] rejects,
/// or `retry` runs out.
async fn with_retry<T, F, Fut>(
    retry: BlobRetry,
    mut step: F,
) -> Result<T, ApiError<BlobErrorCode>>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, ApiError<BlobErrorCode>>>,
{
    let mut attempt = 0;
    loop {
        match step().await {
            Err(e) if attempt < retry.retries && passes(&e) => {
                tokio::time::sleep(retry.wait(attempt)).await;
                attempt += 1;
            }
            result => return result,
        }
    }
}

/// Whether a failed step is worth sending again. Network errors and 5xx
/// replies are: resending a part replaces it, a completion that already
/// landed is read back, and aborting is idempotent.
fn passes(e: &ApiError<BlobErrorCode>) -> bool {
    matches!(
        e,
        ApiError::Transport(_)
            | ApiError::Http {
                status: 500..=599,
                ..
            }
            | ApiError::Service {
                code: BlobErrorCode::UploadFailed
            }
    ) || e.is_retryable()
}

#[cfg(test)]
mod tests {
    use super::{PREFERRED_PART, part_size};
    use crate::types::BlobChunkLimits;

    const MIB: u64 = 1024 * 1024;

    fn limits(min: u64, max: u64, parts: u32) -> BlobChunkLimits {
        BlobChunkLimits {
            min_size: min,
            max_size: max,
            max_parts: parts,
            max_object_size: 10 * 1024 * MIB,
        }
    }

    #[test]
    fn uses_16_mib_within_the_default_limits() {
        let size = part_size(10 * 1024 * MIB, limits(5 * MIB, 32 * MIB, 2048));
        assert_eq!(size, PREFERRED_PART);
    }

    #[test]
    fn grows_parts_to_fit_the_part_limit() {
        // 100 parts of 16 MiB would not fit in 64.
        let size = part_size(1600 * MIB, limits(5 * MIB, 32 * MIB, 64));
        assert_eq!(size, 25 * MIB);
    }

    #[test]
    fn stays_within_the_size_limits() {
        assert_eq!(part_size(1, limits(20 * MIB, 32 * MIB, 2048)), 20 * MIB);
        assert_eq!(part_size(1, limits(MIB, 8 * MIB, 2048)), 8 * MIB);
        assert_eq!(
            part_size(u64::MAX, limits(5 * MIB, 32 * MIB, 1)),
            32 * MIB
        );
        assert_eq!(part_size(0, limits(0, 0, 0)), 1);
    }
}
