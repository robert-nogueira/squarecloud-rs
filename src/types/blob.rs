use std::{collections::BTreeMap, time::Duration};

use jiff::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use crate::errors::BlobItemError;

/// Options for a blob upload request.
///
/// Superseded by [`BlobUploadOptions`], which also covers visibility,
/// overwriting, caching, disposition, metadata and checksums.
#[derive(Debug, Clone, Default)]
#[deprecated(
    since = "0.6.2",
    note = "use `BlobUploadOptions` with `BlobResource::upload_with`"
)]
pub struct UploadOptions {
    /// Folder path for the object: up to 8 segments separated by `/` and
    /// 256 characters in total, each segment following the same pattern as
    /// the object name (letters, digits, `_`, `.` and `-`).
    pub prefix: Option<String>,
    /// Days until the object is deleted, from 1 to 1825. Sent as
    /// [`BlobExpiry::Days`].
    #[deprecated(
        since = "0.5.0",
        note = "use `expiry`, which also accepts hours; ignored when `expiry` is set"
    )]
    pub expire: Option<u16>,
    /// How long until the object is deleted. When omitted, the account's
    /// rule for the prefix decides.
    pub expiry: Option<BlobExpiry>,
    /// When `true`, a random suffix is added to the name so the URL can't
    /// be guessed and a new upload never replaces an old one.
    pub security_hash: Option<bool>,
    /// When `true`, browsers receive `Content-Disposition: attachment` and
    /// download the file instead of previewing it.
    pub auto_download: Option<bool>,
}

#[allow(deprecated)]
impl From<UploadOptions> for BlobUploadOptions {
    fn from(old: UploadOptions) -> Self {
        BlobUploadOptions {
            prefix: old.prefix,
            expiry: old.expiry.or(old.expire.map(BlobExpiry::Days)),
            security_hash: old.security_hash,
            auto_download: old.auto_download,
            ..Default::default()
        }
    }
}

/// Options for
/// [`BlobResource::upload_with`](crate::resources::BlobResource::upload_with)
/// and for opening a chunked upload. Only what is set is sent; for the rest,
/// the account's rule for the prefix or the API default applies.
///
/// ```
/// use squarecloud::types::{BlobExpiry, BlobUploadOptions};
///
/// let options = BlobUploadOptions::new()
///     .prefix("invoices")
///     .private(true)
///     .expiry(BlobExpiry::Days(30))
///     .metadata("customer", "42");
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct BlobUploadOptions {
    pub(crate) prefix: Option<String>,
    pub(crate) private: Option<bool>,
    pub(crate) expiry: Option<BlobExpiry>,
    pub(crate) security_hash: Option<bool>,
    pub(crate) overwrite: Option<bool>,
    pub(crate) disposition: Option<BlobDisposition>,
    pub(crate) auto_download: Option<bool>,
    pub(crate) cache_control: Option<String>,
    pub(crate) metadata: BTreeMap<String, String>,
    pub(crate) checksum_sha256: Option<String>,
}

impl BlobUploadOptions {
    /// Options that set nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Folder path for the object: up to 8 segments separated by `/` and
    /// 256 characters in total, each following the pattern of the name.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// `true` stores the object without a public URL. Private objects
    /// always get a security hash.
    #[must_use]
    pub fn private(mut self, private: bool) -> Self {
        self.private = Some(private);
        self
    }

    /// Deletes the object after this long.
    #[must_use]
    pub fn expiry(mut self, expiry: BlobExpiry) -> Self {
        self.expiry = Some(expiry);
        self
    }

    /// `true` adds a random suffix to the name, so the URL cannot be
    /// guessed and a new upload never replaces an old one. `false` is
    /// refused on a private object.
    #[must_use]
    pub fn security_hash(mut self, on: bool) -> Self {
        self.security_hash = Some(on);
        self
    }

    /// `false` refuses to replace an object with the same name and prefix
    /// ([`PostObjectsError::ObjectAlreadyExists`](crate::errors::PostObjectsError::ObjectAlreadyExists)).
    /// The API default is `true`.
    #[must_use]
    pub fn overwrite(mut self, on: bool) -> Self {
        self.overwrite = Some(on);
        self
    }

    /// Whether browsers open the object or download it under its original
    /// name.
    #[must_use]
    pub fn disposition(mut self, disposition: BlobDisposition) -> Self {
        self.disposition = Some(disposition);
        self
    }

    /// `true` makes browsers download the object instead of opening it,
    /// whatever its type.
    #[must_use]
    pub fn auto_download(mut self, on: bool) -> Self {
        self.auto_download = Some(on);
        self
    }

    /// How long the CDN and browsers keep the object: `"immutable"`,
    /// `"max-age=N"` (60 to 31536000 seconds; outside Enterprise, under a
    /// day is raised to a day) or `"no-cache"` (Enterprise only).
    #[must_use]
    pub fn cache_control(mut self, value: impl Into<String>) -> Self {
        self.cache_control = Some(value.into());
        self
    }

    /// Adds a metadata entry, returned by
    /// [`BlobResource::info`](crate::resources::BlobResource::info). Keys
    /// use `a-z`, `0-9` and `-`; up to 5 keys and 512 bytes in total. Pro
    /// and Enterprise only.
    #[must_use]
    pub fn metadata(
        mut self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// The SHA-256 of the file, as 64 lowercase hex characters. When it does
    /// not match, nothing is stored
    /// ([`PostObjectsError::ChecksumMismatch`](crate::errors::PostObjectsError::ChecksumMismatch)).
    #[must_use]
    pub fn checksum_sha256(mut self, hex: impl Into<String>) -> Self {
        self.checksum_sha256 = Some(hex.into());
        self
    }

    /// The query parameters these options send, in a fixed order.
    pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
        let mut q = Vec::new();
        if let Some(prefix) = &self.prefix {
            q.push(("prefix", prefix.clone()));
        }
        if let Some(private) = self.private {
            q.push(("private", private.to_string()));
        }
        if let Some(expiry) = self.expiry {
            q.push(("expire", expiry.to_query()));
        }
        if let Some(on) = self.security_hash {
            q.push(("security_hash", on.to_string()));
        }
        if let Some(on) = self.overwrite {
            q.push(("overwrite", on.to_string()));
        }
        if let Some(disposition) = self.disposition {
            q.push(("disposition", disposition.as_str().to_owned()));
        }
        if let Some(on) = self.auto_download {
            q.push(("auto_download", on.to_string()));
        }
        if let Some(cache) = &self.cache_control {
            q.push(("cache_control", cache.clone()));
        }
        if !self.metadata.is_empty() {
            let json = serde_json::to_string(&self.metadata)
                .expect("a map of strings always serializes");
            q.push(("metadata", json));
        }
        if let Some(hex) = &self.checksum_sha256 {
            q.push(("checksum_sha256", hex.clone()));
        }
        q
    }
}

/// Whether browsers open a blob object or download it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum BlobDisposition {
    /// Open in the browser.
    Inline,
    /// Download, under the original file name.
    Attachment,
}

impl BlobDisposition {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            BlobDisposition::Inline => "inline",
            BlobDisposition::Attachment => "attachment",
        }
    }
}

/// How long until a blob object is deleted automatically.
///
/// The API accepts from 1 hour to 1825 days and answers
/// [`PostObjectsError::InvalidObjectExpire`](crate::errors::PostObjectsError::InvalidObjectExpire)
/// outside that range; expiries under 7 days need the Enterprise plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlobExpiry {
    /// A number of hours.
    Hours(u32),
    /// A number of days.
    Days(u16),
}

impl BlobExpiry {
    pub(crate) fn to_query(self) -> String {
        match self {
            Self::Hours(hours) => format!("{hours}h"),
            Self::Days(days) => format!("{days}d"),
        }
    }
}

/// A blob object returned immediately after a successful upload.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobObject {
    /// Unique object identifier, starting with `pub/` or `prv/`. Treat it
    /// as opaque: it changes when the object changes visibility or expiry.
    pub id: String,
    /// The name sent in the request.
    pub name: String,
    /// The prefix, when one was sent.
    #[serde(default)]
    pub prefix: Option<String>,
    /// Size of the uploaded object in bytes.
    pub size: u64,
    /// Whether the object is private.
    pub private: bool,
    /// Public URL of the object, or `None` for a private object.
    pub url: Option<String>,
    /// When the object will be deleted, if it expires.
    #[serde(default)]
    pub expires_at: Option<Timestamp>,
    /// SHA-256 of the stored object, in hex.
    pub sha256: String,
    /// `true` when the upload replaced an object with the same name.
    pub replaced: bool,
}

/// A single entry in the blob object listing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobListItem {
    /// Unique object identifier.
    pub id: String,
    /// Size in bytes.
    pub size: u64,
    /// Timestamp when the object was created.
    pub created_at: Timestamp,
    /// Timestamp when the object will expire, if applicable.
    pub expires_at: Option<Timestamp>,
    /// Whether the object is private.
    pub private: bool,
    /// Public URL of the object, or `None` for a private object.
    #[serde(default)]
    pub url: Option<String>,
    /// The object's ETag; it changes when the content changes.
    pub etag: String,
}

/// Paginated list of blob objects.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobObjectList {
    /// The objects returned for this page.
    pub objects: Vec<BlobListItem>,
    /// Opaque token to pass as `continuation_token` to retrieve the next
    /// page; `None` on the last page.
    #[serde(default, rename = "continuationToken")]
    pub continuation_token: Option<String>,
    /// The folders below the prefix, each ending in `/`. Filled only with
    /// [`BlobListOptions::folders`].
    #[serde(default)]
    pub folders: Vec<String>,
}

/// Current usage statistics for the blob plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobUsage {
    /// Number of objects stored.
    pub objects: u64,
    /// Total storage used in bytes.
    pub storage: u64,
}

/// Included storage limit from the subscribed plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobPlan {
    /// Bytes of storage included in the plan at no extra cost.
    pub included: u64,
    /// The previous quota while a transition lasts; `None` otherwise.
    #[serde(default)]
    pub legacy: Option<BlobLegacyQuota>,
}

/// A previous storage quota still in force, in [`BlobPlan::legacy`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobLegacyQuota {
    /// The previous quota, in bytes.
    pub included: u64,
    /// When it ends; `None` for a lifetime plan.
    #[serde(default)]
    pub until: Option<Timestamp>,
}

/// The paid storage above the included quota, in [`BlobStats::overage`].
/// It is turned on and off from the dashboard.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobOverage {
    /// Whether overage is on.
    pub enabled: bool,
    /// The cap above the included quota, in bytes; 0 when overage is off.
    pub cap: u64,
    /// Whether overage is paused because an overage invoice is unpaid.
    pub suspended: bool,
    /// What storage can reach through uploads, in bytes.
    pub limit: u64,
    /// The highest cap the plan allows, in GB: `Some(0)` when the plan has
    /// no overage, `None` when there is no ceiling.
    #[serde(default)]
    pub max_gb: Option<u64>,
}

/// Today's downloads against the daily limit, in
/// [`BlobStats::downloads`]. Files served from the CDN do not count.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobDownloads {
    /// Data downloaded today (UTC), in bytes.
    pub bytes: u64,
    /// Downloads today (UTC).
    pub count: u64,
    /// Today's limit of data downloaded, in bytes.
    pub limit_bytes: u64,
    /// The plan's daily limit of downloads.
    pub limit_count: u64,
    /// When the count starts over (00:00 UTC).
    pub resets_at: Timestamp,
}

/// One day of storage, in [`BlobMonth::daily`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobDailyUsage {
    /// The day (UTC).
    pub day: Date,
    /// The storage counted that day, in bytes.
    pub storage: u64,
    /// The storage billed that day, in bytes: what was above the included
    /// quota, up to the overage cap.
    pub billable: u64,
}

/// Estimated billing breakdown for the current billing period.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct BlobBilling {
    /// Extra storage in bytes beyond the included quota.
    pub extra_storage: u64,
    /// Cost of the extra storage (currency determined by the account).
    pub storage_price: f64,
    /// Cost based on the number of objects stored.
    pub objects_price: f64,
    /// Combined cost estimate for the billing period.
    pub total_estimate: f64,
    /// The month's projected average billable storage, in bytes.
    #[serde(default)]
    pub billable: Option<u64>,
    /// The overage price per GB-month, in BRL.
    #[serde(default, rename = "pricePerGB")]
    pub price_per_gb: Option<f64>,
    /// GB-months billed at `price_per_gb` before the lower price applies.
    #[serde(default, rename = "tierGB")]
    pub tier_gb: Option<f64>,
    /// The price per GB-month past `tier_gb`, in BRL.
    #[serde(default, rename = "tierPricePerGB")]
    pub tier_price_per_gb: Option<f64>,
    /// The minimum of a usage invoice, in BRL, for Blob Storage and the AI
    /// Gateway together.
    #[serde(default)]
    pub minimum: Option<f64>,
}

/// Storage usage averaged over the current month.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobMonth {
    /// Days of the current month (UTC) that have a usage sample.
    pub days: u32,
    /// Average of those daily samples, in bytes.
    pub average_storage: f64,
    /// One entry per day of the month so far.
    #[serde(default)]
    pub daily: Vec<BlobDailyUsage>,
}

/// Full statistics for the blob storage account.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobStats {
    /// Current usage figures.
    pub usage: BlobUsage,
    /// Plan limits.
    pub plan: BlobPlan,
    /// Billing estimates for the current period.
    pub billing: BlobBilling,
    /// This month's average usage; `None` until the month has a sample.
    #[serde(default)]
    pub month: Option<BlobMonth>,
    /// The overage settings.
    #[serde(default)]
    pub overage: Option<BlobOverage>,
    /// Today's downloads against the daily limit.
    #[serde(default)]
    pub downloads: Option<BlobDownloads>,
}

/// Options for
/// [`BlobResource::list_with`](crate::resources::BlobResource::list_with).
///
/// The order of the results is not guaranteed, and a page can hold fewer
/// than `limit` objects while more remain: keep requesting until
/// `continuation_token` is `None`.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct BlobListOptions {
    pub(crate) prefix: Option<String>,
    pub(crate) folders: bool,
    pub(crate) private: Option<bool>,
    pub(crate) limit: Option<u16>,
    pub(crate) cursor: Option<String>,
}

impl BlobListOptions {
    /// Lists everything, up to 1000 entries per page.
    pub fn new() -> Self {
        Self::default()
    }

    /// Only objects whose path starts with `prefix` (such as `"images/"`).
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Groups what is below the next `/` into
    /// [`BlobObjectList::folders`] instead of listing it, like a directory
    /// listing.
    #[must_use]
    pub fn folders(mut self) -> Self {
        self.folders = true;
        self
    }

    /// `true` lists only private objects, `false` only public ones.
    #[must_use]
    pub fn private(mut self, private: bool) -> Self {
        self.private = Some(private);
        self
    }

    /// Entries per page, from 1 to 1000.
    #[must_use]
    pub fn limit(mut self, limit: u16) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Continues from the
    /// [`continuation_token`](BlobObjectList::continuation_token) of the
    /// previous page.
    #[must_use]
    pub fn cursor(mut self, token: impl Into<String>) -> Self {
        self.cursor = Some(token.into());
        self
    }
}

/// The outcome of
/// [`BlobResource::delete_many`](crate::resources::BlobResource::delete_many).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobDeleteResult {
    /// The ids that were deleted.
    #[serde(default)]
    pub deleted: Vec<String>,
    /// The ids that did not exist.
    #[serde(default)]
    pub not_found: Vec<String>,
    /// The ids that could not be deleted. Retry them.
    #[serde(default)]
    pub failed: Vec<BlobDeleteFailure>,
}

/// An object a batch delete could not remove, in
/// [`BlobDeleteResult::failed`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobDeleteFailure {
    /// The object id.
    pub id: String,
    /// Why, such as [`BlobItemError::ObjectBusy`].
    pub code: BlobItemError,
}

/// Everything Blob Storage knows about one object, from
/// [`BlobResource::info`](crate::resources::BlobResource::info).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobObjectInfo {
    /// The object id.
    pub id: String,
    /// The size, in bytes.
    pub size: u64,
    /// The `Content-Type` it is served with, derived from its extension.
    pub content_type: String,
    /// The ETag; it changes when the content changes.
    pub etag: String,
    /// When the object was written. Changing its visibility, expiry or
    /// headers rewrites it and resets this date.
    pub created_at: Timestamp,
    /// When the object will be deleted; `None` when it does not expire.
    #[serde(default)]
    pub expires_at: Option<Timestamp>,
    /// Whether the object is private.
    pub private: bool,
    /// The public URL, or `None` for a private object.
    #[serde(default)]
    pub url: Option<String>,
    /// The `Cache-Control` header, or `None` when the CDN default applies.
    #[serde(default)]
    pub cache_control: Option<String>,
    /// The `Content-Disposition` header, if any.
    #[serde(default)]
    pub content_disposition: Option<String>,
    /// The file name as uploaded.
    #[serde(default)]
    pub original_name: Option<String>,
    /// The object's metadata.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

/// The changes to make to objects with
/// [`BlobResource::update`](crate::resources::BlobResource::update). Only
/// what is set is sent.
///
/// Changing the visibility or the expiry **changes the object's id** (and
/// its public URL); read the new one from the result.
///
/// ```
/// use squarecloud::types::{BlobExpiry, BlobUpdate};
///
/// let update = BlobUpdate::new()
///     .expiry(BlobExpiry::Days(7))
///     .remove_metadata("draft");
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct BlobUpdate {
    pub(crate) private: Option<bool>,
    /// `Some(None)` removes the expiry.
    pub(crate) expiry: Option<Option<BlobExpiry>>,
    /// `Some(None)` restores the default cache.
    pub(crate) cache_control: Option<Option<String>>,
    /// `Some(None)` removes the header.
    pub(crate) disposition: Option<Option<BlobDisposition>>,
    /// `Some(None)` removes every key; a `None` value removes one key.
    pub(crate) metadata: Option<Option<BTreeMap<String, Option<String>>>>,
}

impl BlobUpdate {
    /// An update that changes nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// `true` makes the object private; `false` publishes it.
    #[must_use]
    pub fn private(mut self, private: bool) -> Self {
        self.private = Some(private);
        self
    }

    /// A new expiry, counted from now.
    #[must_use]
    pub fn expiry(mut self, expiry: BlobExpiry) -> Self {
        self.expiry = Some(Some(expiry));
        self
    }

    /// Keeps the object forever.
    #[must_use]
    pub fn no_expiry(mut self) -> Self {
        self.expiry = Some(None);
        self
    }

    /// Sets the cache, as in [`BlobUploadOptions::cache_control`].
    #[must_use]
    pub fn cache_control(mut self, value: impl Into<String>) -> Self {
        self.cache_control = Some(Some(value.into()));
        self
    }

    /// Goes back to the default cache, `public, max-age=31536000`.
    #[must_use]
    pub fn default_cache(mut self) -> Self {
        self.cache_control = Some(None);
        self
    }

    /// Sets the disposition.
    #[must_use]
    pub fn disposition(mut self, disposition: BlobDisposition) -> Self {
        self.disposition = Some(Some(disposition));
        self
    }

    /// Removes the `Content-Disposition` header.
    #[must_use]
    pub fn no_disposition(mut self) -> Self {
        self.disposition = Some(None);
        self
    }

    /// Sets or changes one metadata key. Pro and Enterprise only.
    #[must_use]
    pub fn metadata(
        self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.metadata_entry(key.into(), Some(value.into()))
    }

    /// Removes one metadata key.
    #[must_use]
    pub fn remove_metadata(self, key: impl Into<String>) -> Self {
        self.metadata_entry(key.into(), None)
    }

    /// Removes every metadata key. Later calls to
    /// [`metadata`](Self::metadata) start a new set of changes instead.
    #[must_use]
    pub fn clear_metadata(mut self) -> Self {
        self.metadata = Some(None);
        self
    }

    fn metadata_entry(mut self, key: String, value: Option<String>) -> Self {
        if let Some(Some(entries)) = &mut self.metadata {
            entries.insert(key, value);
        } else {
            self.metadata = Some(Some(BTreeMap::from([(key, value)])));
        }
        self
    }
}

/// The result for one object of
/// [`BlobResource::update`](crate::resources::BlobResource::update).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobUpdateResult {
    /// The id as sent.
    pub object: String,
    /// Whether every change was applied.
    pub ok: bool,
    /// Why the object failed, when `ok` is `false`.
    #[serde(default)]
    pub code: Option<BlobItemError>,
    /// Whether the id changed.
    #[serde(default)]
    pub changed: bool,
    /// The current id of the object. Store it. `None` when `ok` is `false`.
    #[serde(default)]
    pub id: Option<String>,
    /// Whether the object is private. `None` when `ok` is `false`.
    #[serde(default)]
    pub private: Option<bool>,
    /// The public URL; `None` for a private object or when `ok` is
    /// `false`.
    #[serde(default)]
    pub url: Option<String>,
    /// The size, in bytes. `None` when `ok` is `false`.
    #[serde(default)]
    pub size: Option<u64>,
    /// When the object will be deleted; `None` when it does not expire or
    /// `ok` is `false`.
    #[serde(default)]
    pub expires_at: Option<Timestamp>,
}

/// Where a copy goes, for
/// [`BlobResource::copy`](crate::resources::BlobResource::copy). The copy
/// keeps the source's extension, content type, cache, disposition and
/// metadata.
///
/// ```
/// use squarecloud::types::BlobCopy;
///
/// // Rename `IMG_2041` to `posts/launch/cover`, removing the source.
/// let copy = BlobCopy::to("cover").prefix("posts/launch").move_source();
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct BlobCopy {
    pub(crate) name: String,
    pub(crate) prefix: Option<String>,
    pub(crate) private: Option<bool>,
    /// `Some(None)` removes the expiry.
    pub(crate) expiry: Option<Option<BlobExpiry>>,
    pub(crate) security_hash: Option<bool>,
    pub(crate) move_source: bool,
    pub(crate) overwrite: bool,
}

impl BlobCopy {
    /// A copy named `name` (without extension), at the root unless
    /// [`prefix`](Self::prefix) says otherwise.
    pub fn to(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            prefix: None,
            private: None,
            expiry: None,
            security_hash: None,
            move_source: false,
            overwrite: false,
        }
    }

    /// The copy's prefix.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// The copy's visibility; the source's by default.
    #[must_use]
    pub fn private(mut self, private: bool) -> Self {
        self.private = Some(private);
        self
    }

    /// A new expiry for the copy, counted from now. Without it the copy
    /// keeps the source's expiry date.
    #[must_use]
    pub fn expiry(mut self, expiry: BlobExpiry) -> Self {
        self.expiry = Some(Some(expiry));
        self
    }

    /// The copy does not expire.
    #[must_use]
    pub fn no_expiry(mut self) -> Self {
        self.expiry = Some(None);
        self
    }

    /// Adds a random suffix to the new name. Private copies always get it.
    #[must_use]
    pub fn security_hash(mut self, on: bool) -> Self {
        self.security_hash = Some(on);
        self
    }

    /// Removes the source once the copy succeeds: a move or a rename.
    #[must_use]
    pub fn move_source(mut self) -> Self {
        self.move_source = true;
        self
    }

    /// Replaces an object already at the destination instead of failing with
    /// [`PostObjectsCopyError::ObjectAlreadyExists`](crate::errors::PostObjectsCopyError::ObjectAlreadyExists).
    #[must_use]
    pub fn overwrite(mut self) -> Self {
        self.overwrite = true;
        self
    }
}

/// The object a copy created, from
/// [`BlobResource::copy`](crate::resources::BlobResource::copy).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobCopied {
    /// The id of the new object.
    pub id: String,
    /// Whether the new object is private.
    pub private: bool,
    /// The public URL of the new object, or `None` when private.
    #[serde(default)]
    pub url: Option<String>,
    /// When the new object will be deleted, if it expires.
    #[serde(default)]
    pub expires_at: Option<Timestamp>,
    /// The size, in bytes.
    pub size: u64,
    /// The id of the source.
    pub source: String,
    /// Whether the source was removed.
    pub moved: bool,
    /// Whether an object at the destination was replaced.
    pub replaced: bool,
}

/// Options for
/// [`BlobResource::download_url`](crate::resources::BlobResource::download_url).
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct BlobDownloadOptions {
    pub(crate) expires_in: Option<u32>,
    pub(crate) disposition: Option<BlobDisposition>,
    pub(crate) filename: Option<String>,
}

impl BlobDownloadOptions {
    /// The API defaults: a one-hour temporary link for a private object,
    /// the public URL for a public one.
    pub fn new() -> Self {
        Self::default()
    }

    /// How long a temporary link lasts, from 60 to 86400 seconds.
    #[must_use]
    pub fn expires_in(mut self, seconds: u32) -> Self {
        self.expires_in = Some(seconds);
        self
    }

    /// Open or download. Always produces a temporary link, even for a
    /// public object.
    #[must_use]
    pub fn disposition(mut self, disposition: BlobDisposition) -> Self {
        self.disposition = Some(disposition);
        self
    }

    /// The name the browser saves the file as; implies
    /// [`BlobDisposition::Attachment`] unless set otherwise. Always produces
    /// a temporary link.
    #[must_use]
    pub fn filename(mut self, name: impl Into<String>) -> Self {
        self.filename = Some(name.into());
        self
    }
}

/// A link to read an object, from
/// [`BlobResource::download_url`](crate::resources::BlobResource::download_url).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobDownloadLink {
    /// A temporary link on `files.squarecloud.dev`, or the public URL.
    pub url: String,
    /// When the temporary link expires; `None` for a public URL.
    #[serde(default)]
    pub expires_at: Option<Timestamp>,
    /// Whether the object is private.
    pub private: bool,
    /// The size, in bytes.
    pub size: u64,
    /// The `Content-Type` the object is served with.
    pub content_type: String,
}

/// How
/// [`BlobResource::upload_large`](crate::resources::BlobResource::upload_large)
/// retries a step that failed for a passing reason (rate limit, storage
/// briefly unavailable, a network error).
///
/// The default retries 3 times, waiting 1 second, then 2, then 4.
///
/// ```
/// use std::time::Duration;
///
/// use squarecloud::types::BlobRetry;
///
/// // 5 retries, 500 ms apart.
/// let retry = BlobRetry::new()
///     .retries(5)
///     .delay(Duration::from_millis(500))
///     .multiplier(1);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlobRetry {
    pub(crate) retries: u32,
    pub(crate) delay: Duration,
    pub(crate) multiplier: u32,
}

impl Default for BlobRetry {
    fn default() -> Self {
        Self {
            retries: 3,
            delay: Duration::from_secs(1),
            multiplier: 2,
        }
    }
}

impl BlobRetry {
    /// The default: 3 retries, waiting 1, 2 and 4 seconds.
    pub fn new() -> Self {
        Self::default()
    }

    /// Never retries: the first failure ends the step.
    pub fn none() -> Self {
        Self::default().retries(0)
    }

    /// How many times a step is retried after its first attempt.
    #[must_use]
    pub fn retries(mut self, retries: u32) -> Self {
        self.retries = retries;
        self
    }

    /// The wait before the first retry.
    #[must_use]
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// What each wait is multiplied by for the next retry; `1` keeps it
    /// fixed.
    #[must_use]
    pub fn multiplier(mut self, multiplier: u32) -> Self {
        self.multiplier = multiplier;
        self
    }

    /// The wait before retry number `retry` (0 for the first).
    pub(crate) fn wait(&self, retry: u32) -> Duration {
        let factor = self.multiplier.checked_pow(retry).unwrap_or(u32::MAX);
        self.delay.saturating_mul(factor)
    }
}

/// A chunked upload just opened, from
/// [`BlobResource::start_chunked`](crate::resources::BlobResource::start_chunked).
///
/// The [`upload`](Self::upload) token is the whole state of the upload:
/// keep it to send the parts, complete or abort. Uploads idle for 24 hours
/// are aborted automatically.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobChunkedUpload {
    /// The opaque upload token.
    pub upload: String,
    /// The id the object will have once completed.
    pub id: String,
    /// Whether the object will be private.
    pub private: bool,
    /// The public URL the object will have, or `None` when private.
    #[serde(default)]
    pub url: Option<String>,
    /// When the object will be deleted, if it expires.
    #[serde(default)]
    pub expires_at: Option<Timestamp>,
    /// The name sent in the request.
    pub name: String,
    /// The prefix, when one was sent.
    #[serde(default)]
    pub prefix: Option<String>,
    /// The limits of this upload. Read them rather than hardcoding them.
    pub chunk: BlobChunkLimits,
}

/// The limits of a chunked upload, in [`BlobChunkedUpload::chunk`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobChunkLimits {
    /// The smallest part, in bytes; the last part may be smaller.
    pub min_size: u64,
    /// The largest part, in bytes.
    pub max_size: u64,
    /// The most parts an object can have.
    pub max_parts: u32,
    /// The largest object, in bytes.
    pub max_object_size: u64,
}

/// A part of a chunked upload that the API stored.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobChunkPart {
    /// The part number.
    pub part: u32,
    /// The size of the part, in bytes.
    pub size: u64,
    /// The part's ETag. Informational: completing reads the part list on
    /// the server.
    pub etag: String,
}

/// The parts of an open chunked upload already stored, from
/// [`BlobResource::chunked_status`](crate::resources::BlobResource::chunked_status).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobChunkedStatus {
    /// The id the object will have once completed.
    pub id: String,
    /// The stored parts.
    pub parts: Vec<BlobChunkPart>,
    /// The lowest part number not stored yet.
    pub next_part: u32,
    /// The bytes stored so far.
    pub size_so_far: u64,
}

/// The object a chunked upload created, from
/// [`BlobResource::complete_chunked`](crate::resources::BlobResource::complete_chunked)
/// and
/// [`BlobResource::upload_large`](crate::resources::BlobResource::upload_large).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobCompletedUpload {
    /// The id of the stored object.
    pub id: String,
    /// Whether the object is private.
    pub private: bool,
    /// The public URL, or `None` for a private object.
    #[serde(default)]
    pub url: Option<String>,
    /// When the object will be deleted, if it expires.
    #[serde(default)]
    pub expires_at: Option<Timestamp>,
    /// The size of the object, in bytes.
    pub size: u64,
    /// How many parts were assembled.
    pub parts: u32,
}

/// A chunked upload started and not yet completed or aborted, from
/// [`BlobResource::open_uploads`](crate::resources::BlobResource::open_uploads).
/// Uploads started through the S3 gateway are included.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobOpenUpload {
    /// The id the object will have once completed.
    pub id: String,
    /// When the upload was opened.
    pub initiated: Timestamp,
    /// The token to resume or abort it.
    pub upload: String,
}

/// A rule of the account, as [`BlobResource::rules`] returns it.
///
/// [`BlobResource::rules`]: crate::resources::BlobResource::rules
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobPrefixRule {
    /// The prefix the rule applies to, ending in `/`.
    pub prefix: String,
    /// Default visibility of new files.
    #[serde(default)]
    pub private: Option<bool>,
    /// Default expiry of new files, such as `"30d"` or `"6h"`.
    #[serde(default)]
    pub expire: Option<String>,
    /// Maximum file size, in bytes.
    #[serde(default)]
    pub max_size: Option<u64>,
    /// Accepted extensions, lowercase and without the dot. Empty when any
    /// extension is accepted.
    #[serde(default)]
    pub extensions: Vec<String>,
    /// Default cache of new files.
    #[serde(default)]
    pub cache_control: Option<String>,
    /// Days after which files are deleted.
    #[serde(default)]
    pub delete_after_days: Option<u16>,
    /// When the rule was saved.
    pub created_at: Timestamp,
    /// When automatic deletion starts to act, 24 hours after `created_at`.
    /// Only with `delete_after_days`.
    #[serde(default)]
    pub active_from: Option<Timestamp>,
}

/// A rule to save with [`BlobResource::set_rules`]: defaults and limits
/// for the files under one prefix.
///
/// ```
/// use squarecloud::types::{BlobExpiry, BlobRule};
///
/// let invoices = BlobRule::new("invoices").private(true).extensions(["pdf"]);
/// let tmp = BlobRule::new("tmp").delete_after_days(7);
/// let drafts = BlobRule::new("drafts").expiry(BlobExpiry::Days(30));
/// ```
///
/// [`BlobResource::set_rules`]: crate::resources::BlobResource::set_rules
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct BlobRule {
    pub(crate) prefix: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) private: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) expire: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) max_size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) extensions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cache_control: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) delete_after_days: Option<u16>,
}

impl BlobRule {
    /// A rule for `prefix`, same pattern as
    /// [`BlobUploadOptions::prefix`]. It covers `prefix/...`, not
    /// `prefix-old/...`.
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            private: None,
            expire: None,
            max_size: None,
            extensions: None,
            cache_control: None,
            delete_after_days: None,
        }
    }

    /// Default visibility of new files.
    #[must_use]
    pub fn private(mut self, private: bool) -> Self {
        self.private = Some(private);
        self
    }

    /// Default expiry of new files. Under 7 days needs Enterprise.
    #[must_use]
    pub fn expiry(mut self, expiry: BlobExpiry) -> Self {
        self.expire = Some(expiry.to_query());
        self
    }

    /// Maximum file size, from 512 bytes to 10 GiB.
    #[must_use]
    pub fn max_size(mut self, bytes: u64) -> Self {
        self.max_size = Some(bytes);
        self
    }

    /// Accepted extensions, 1 to 50, lowercase and without the dot
    /// (`"pdf"`, `"tar.gz"`).
    #[must_use]
    pub fn extensions<I, S>(mut self, extensions: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.extensions =
            Some(extensions.into_iter().map(Into::into).collect());
        self
    }

    /// Default cache of new files, as in
    /// [`BlobUploadOptions::cache_control`].
    #[must_use]
    pub fn cache_control(mut self, value: impl Into<String>) -> Self {
        self.cache_control = Some(value.into());
        self
    }

    /// Deletes files this many days after they were written, from 1 to
    /// 3650. Under 7 needs Enterprise. Deletion starts 24 hours after the
    /// rule is saved.
    #[must_use]
    pub fn delete_after_days(mut self, days: u16) -> Self {
        self.delete_after_days = Some(days);
        self
    }
}

/// A saved rule turned back into one to send, so the current rules can be
/// changed and saved again.
impl From<&BlobPrefixRule> for BlobRule {
    fn from(rule: &BlobPrefixRule) -> Self {
        let prefix = rule.prefix.strip_suffix('/').unwrap_or(&rule.prefix);
        Self {
            prefix: prefix.to_owned(),
            private: rule.private,
            expire: rule.expire.clone(),
            max_size: rule.max_size,
            extensions: (!rule.extensions.is_empty())
                .then(|| rule.extensions.clone()),
            cache_control: rule.cache_control.clone(),
            delete_after_days: rule.delete_after_days,
        }
    }
}

/// What a token from [`BlobResource::create_upload_token`] allows: the
/// values it pins and its limits. Unpinned values are chosen by whoever
/// uploads with it.
///
/// ```
/// use squarecloud::types::BlobUploadToken;
///
/// let token = BlobUploadToken::new()
///     .prefix("avatars/123")
///     .allowed_extensions(["png", "jpg", "webp"])
///     .max_size(2 * 1024 * 1024)
///     .expires_in(300);
/// ```
///
/// [`BlobResource::create_upload_token`]:
/// crate::resources::BlobResource::create_upload_token
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct BlobUploadToken {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) private: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) security_hash: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) expire: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) max_size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) allowed_extensions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) metadata: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) expires_in: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) max_uses: Option<u32>,
}

impl BlobUploadToken {
    /// A token that pins nothing, valid for 15 minutes and one upload.
    pub fn new() -> Self {
        Self::default()
    }

    /// Pins the file name.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Pins the prefix; an upload with another one is refused with
    /// [`PostObjectsError::PrefixNotAllowed`](crate::errors::PostObjectsError::PrefixNotAllowed).
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Pins the visibility.
    #[must_use]
    pub fn private(mut self, private: bool) -> Self {
        self.private = Some(private);
        self
    }

    /// Only with [`name`](Self::name): `false` lets the upload replace the
    /// file with that name. Otherwise the name always gets a hash.
    #[must_use]
    pub fn security_hash(mut self, on: bool) -> Self {
        self.security_hash = Some(on);
        self
    }

    /// Pins the expiry. Under 7 days needs Enterprise.
    #[must_use]
    pub fn expiry(mut self, expiry: BlobExpiry) -> Self {
        self.expire = Some(Some(expiry.to_query()));
        self
    }

    /// Pins no expiry: files uploaded with the token are kept.
    #[must_use]
    pub fn no_expiry(mut self) -> Self {
        self.expire = Some(None);
        self
    }

    /// Maximum file size, from 512 bytes to 10 GiB.
    #[must_use]
    pub fn max_size(mut self, bytes: u64) -> Self {
        self.max_size = Some(bytes);
        self
    }

    /// Accepted extensions, 1 to 20, lowercase and without the dot.
    #[must_use]
    pub fn allowed_extensions<I, S>(mut self, extensions: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.allowed_extensions =
            Some(extensions.into_iter().map(Into::into).collect());
        self
    }

    /// Adds a metadata entry to every file uploaded with the token. Pro and
    /// Enterprise only.
    #[must_use]
    pub fn metadata(
        mut self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// How long the token lasts, from 60 to 3600 seconds. The API default
    /// is 900.
    #[must_use]
    pub fn expires_in(mut self, seconds: u32) -> Self {
        self.expires_in = Some(seconds);
        self
    }

    /// How many uploads the token allows, from 1 to 100. The API default
    /// is 1.
    #[must_use]
    pub fn max_uses(mut self, uses: u32) -> Self {
        self.max_uses = Some(uses);
        self
    }
}

/// A token from [`BlobResource::create_upload_token`]. Its `Debug` output
/// hides the token.
///
/// [`BlobResource::create_upload_token`]:
/// crate::resources::BlobResource::create_upload_token
#[derive(Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobUploadTokenCreated {
    /// The token (`squp_...`), sent as the `Authorization` header of the
    /// upload.
    pub token: String,
    /// When the token expires.
    pub expires_at: Timestamp,
    /// How many uploads the token allows.
    pub max_uses: u32,
}

impl std::fmt::Debug for BlobUploadTokenCreated {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlobUploadTokenCreated")
            .field("token", &"<redacted>")
            .field("expires_at", &self.expires_at)
            .field("max_uses", &self.max_uses)
            .finish()
    }
}

/// Limits of a link from [`BlobResource::create_share`]. Its `Debug`
/// output hides the password.
///
/// For a public file the link leads to its public URL, so the password,
/// the cap and the expiry only protect private files.
///
/// ```
/// use squarecloud::types::BlobShareOptions;
///
/// // A week, at most 5 downloads.
/// let options = BlobShareOptions::new()
///     .expires_in(7 * 24 * 60 * 60)
///     .max_downloads(5);
/// ```
///
/// [`BlobResource::create_share`]:
/// crate::resources::BlobResource::create_share
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlobShareOptions {
    pub(crate) expires_in: Option<u32>,
    pub(crate) max_downloads: Option<u32>,
    pub(crate) password: Option<String>,
}

impl BlobShareOptions {
    /// A link valid for one day, without a cap or a password.
    pub fn new() -> Self {
        Self::default()
    }

    /// How long the link lasts, from 60 seconds to 30 days. The API default
    /// is one day.
    #[must_use]
    pub fn expires_in(mut self, seconds: u32) -> Self {
        self.expires_in = Some(seconds);
        self
    }

    /// How many downloads the link allows, from 1 to 10000. Once spent, the
    /// link answers `410`.
    #[must_use]
    pub fn max_downloads(mut self, downloads: u32) -> Self {
        self.max_downloads = Some(downloads);
        self
    }

    /// A password of 8 to 128 characters asked before downloading. Pro and
    /// Enterprise only.
    #[must_use]
    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }
}

impl std::fmt::Debug for BlobShareOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlobShareOptions")
            .field("expires_in", &self.expires_in)
            .field("max_downloads", &self.max_downloads)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

/// A link just created with
/// [`BlobResource::create_share`](crate::resources::BlobResource::create_share).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobShare {
    /// The share id, for
    /// [`revoke_share`](crate::resources::BlobResource::revoke_share).
    pub id: String,
    /// The link to hand out.
    pub url: String,
    /// When the link expires.
    pub expires_at: Timestamp,
    /// The download cap, if any.
    pub max_downloads: Option<u32>,
    /// Whether the link asks for a password.
    pub password: bool,
    /// The id of the shared file.
    pub object: String,
    /// `true` when the file is public: its public URL still works, so the
    /// link's limits do not restrict access to it.
    pub object_is_public: bool,
}

/// An active link, from
/// [`BlobResource::shares`](crate::resources::BlobResource::shares).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobShareInfo {
    /// The share id.
    pub id: String,
    /// The link.
    pub url: String,
    /// The id of the shared file.
    pub object: String,
    /// When the link expires.
    pub expires_at: Timestamp,
    /// Downloads left, if the link has a cap.
    pub remaining_downloads: Option<u32>,
    /// Whether the link asks for a password.
    pub password: bool,
    /// When the link was created.
    pub created_at: Timestamp,
}

/// The S3 key pair of the API key, from
/// [`BlobResource::s3_credentials`](crate::resources::BlobResource::s3_credentials),
/// for aws-cli, boto3, rclone and the AWS SDKs. Its `Debug` output hides the
/// secret.
#[derive(Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobS3Credentials {
    /// The access key id (`SQ2_...`).
    pub access_key_id: String,
    /// The secret access key.
    pub secret_access_key: String,
    /// The gateway URL.
    pub endpoint: String,
    /// The region to configure, `"auto"`.
    pub region: String,
    /// The buckets of the account: `public` and `private`.
    pub buckets: Vec<String>,
    /// What the pair can do, following the API key's scopes.
    pub access: BlobS3Access,
    /// When the API key, and so the pair, expires.
    pub expires_at: Option<Timestamp>,
}

impl std::fmt::Debug for BlobS3Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlobS3Credentials")
            .field("access_key_id", &self.access_key_id)
            .field("secret_access_key", &"<redacted>")
            .field("endpoint", &self.endpoint)
            .field("region", &self.region)
            .field("buckets", &self.buckets)
            .field("access", &self.access)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Whether S3 credentials can read and write, each over the whole account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BlobS3Access {
    /// Can read every file.
    pub read: bool,
    /// Can write every file.
    pub write: bool,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use std::time::Duration;

    use super::{BlobDisposition, BlobRetry, BlobUpdate};

    #[test]
    fn retry_waits_grow_by_the_multiplier() {
        let retry = BlobRetry::new();
        let waits: Vec<u64> =
            (0..3).map(|n| retry.wait(n).as_secs()).collect();
        assert_eq!(waits, [1, 2, 4]);
        let fixed = retry.delay(Duration::from_millis(500)).multiplier(1);
        assert_eq!(fixed.wait(7), Duration::from_millis(500));
        // Huge exponents saturate instead of overflowing.
        assert_eq!(retry.wait(200), Duration::from_secs(u64::from(u32::MAX)));
        assert_eq!(BlobRetry::none().retries, 0);
    }

    #[test]
    fn disposition_query_values_match_serde() {
        for disposition in
            [BlobDisposition::Inline, BlobDisposition::Attachment]
        {
            assert_eq!(
                serde_json::to_value(disposition).unwrap(),
                disposition.as_str()
            );
        }
    }

    #[test]
    fn metadata_after_clear_starts_a_new_set_of_changes() {
        let update = BlobUpdate::new()
            .clear_metadata()
            .metadata("a", "1")
            .remove_metadata("b");
        let expected = BTreeMap::from([
            ("a".to_owned(), Some("1".to_owned())),
            ("b".to_owned(), None),
        ]);
        assert_eq!(update.metadata, Some(Some(expected)));
    }
}
