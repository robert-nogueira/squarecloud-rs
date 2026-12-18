use reqwest::Method;
use serde_json::json;

use crate::types::{
    BlobDownloadOptions, BlobListOptions, BlobRule, BlobShareOptions,
    BlobUploadOptions, BlobUploadToken,
};

use super::Endpoint;

impl Endpoint {
    pub(crate) fn blob_upload(name: &str, opts: &BlobUploadOptions) -> Self {
        let mut b =
            Self::builder("/objects", Method::POST).query("name", name);
        for (key, value) in opts.query() {
            b = b.query(key, &value);
        }
        b.build()
    }

    pub(crate) fn blob_list_with(opts: &BlobListOptions) -> Self {
        let mut b = Self::builder("/objects", Method::GET);
        if let Some(p) = &opts.prefix {
            b = b.query("prefix", p);
        }
        if opts.folders {
            b = b.query("delimiter", "/");
        }
        if let Some(private) = opts.private {
            b = b.query("private", &private.to_string());
        }
        if let Some(limit) = opts.limit {
            b = b.query("limit", &limit.to_string());
        }
        if let Some(cursor) = &opts.cursor {
            b = b.query("cursor", cursor);
        }
        b.build()
    }

    pub(crate) fn blob_delete_many(objects: &[&str]) -> Self {
        Self::builder("/objects", Method::DELETE)
            .json(json!({ "objects": objects }))
            .build()
    }

    pub(crate) fn blob_info(object: &str) -> Self {
        Self::builder("/objects/info", Method::GET)
            .query("object", object)
            .build()
    }

    pub(crate) fn blob_update(body: serde_json::Value) -> Self {
        Self::builder("/objects", Method::PATCH).json(body).build()
    }

    pub(crate) fn blob_copy(body: serde_json::Value) -> Self {
        Self::builder("/objects/copy", Method::POST)
            .json(body)
            .build()
    }

    pub(crate) fn blob_download(
        object: &str,
        opts: &BlobDownloadOptions,
    ) -> Self {
        let mut b = Self::builder("/objects/download", Method::GET)
            .query("object", object)
            .query("redirect", "false");
        if let Some(seconds) = opts.expires_in {
            b = b.query("expires", &seconds.to_string());
        }
        if let Some(disposition) = opts.disposition {
            b = b.query("disposition", disposition.as_str());
        }
        if let Some(name) = &opts.filename {
            b = b.query("filename", name);
        }
        b.build()
    }

    pub(crate) fn blob_list(
        prefix: Option<&str>,
        continuation_token: Option<&str>,
    ) -> Self {
        let mut b = Self::builder("/objects", Method::GET);
        if let Some(p) = prefix {
            b = b.query("prefix", p);
        }
        if let Some(t) = continuation_token {
            b = b.query("continuationToken", t);
        }
        b.build()
    }

    pub(crate) fn blob_delete(object: &str) -> Self {
        Self::builder("/objects", Method::DELETE)
            .json(json!({ "object": object }))
            .build()
    }

    pub(crate) fn blob_stats() -> Self {
        Self::builder("/account/stats", Method::GET).build()
    }

    pub(crate) fn blob_chunked_init(
        name: &str,
        file_name: &str,
        opts: &BlobUploadOptions,
    ) -> Self {
        let mut b = Self::builder("/objects/chunked", Method::POST)
            .query("name", name)
            .query("filename", file_name);
        for (key, value) in opts.query() {
            b = b.query(key, &value);
        }
        b.build()
    }

    pub(crate) fn blob_chunked_part(upload: &str, part: u32) -> Self {
        Self::builder("/objects/chunked", Method::PUT)
            .query("upload", upload)
            .query("part", &part.to_string())
            .build()
    }

    pub(crate) fn blob_chunked_status(upload: &str) -> Self {
        Self::builder("/objects/chunked", Method::GET)
            .query("upload", upload)
            .build()
    }

    pub(crate) fn blob_chunked_complete(upload: &str) -> Self {
        Self::builder("/objects/chunked", Method::PATCH)
            .json(json!({ "upload": upload }))
            .build()
    }

    pub(crate) fn blob_chunked_abort(upload: &str) -> Self {
        Self::builder("/objects/chunked", Method::DELETE)
            .json(json!({ "upload": upload }))
            .build()
    }

    pub(crate) fn blob_chunked_open() -> Self {
        Self::builder("/objects/chunked/open", Method::GET).build()
    }

    pub(crate) fn blob_rules() -> Self {
        Self::builder("/account/settings", Method::GET).build()
    }

    pub(crate) fn blob_set_rules(rules: &[BlobRule]) -> Self {
        Self::builder("/account/settings", Method::PUT)
            .json(json!({ "rules": rules }))
            .build()
    }

    pub(crate) fn blob_upload_token(token: &BlobUploadToken) -> Self {
        Self::builder("/upload-tokens", Method::POST)
            .json(json!(token))
            .build()
    }

    pub(crate) fn blob_share_create(
        object: &str,
        opts: &BlobShareOptions,
    ) -> Self {
        let mut body = json!({ "object": object });
        if let Some(seconds) = opts.expires_in {
            body["expires_in"] = seconds.into();
        }
        if let Some(downloads) = opts.max_downloads {
            body["max_downloads"] = downloads.into();
        }
        if let Some(password) = &opts.password {
            body["password"] = password.as_str().into();
        }
        Self::builder("/shares", Method::POST).json(body).build()
    }

    pub(crate) fn blob_shares() -> Self {
        Self::builder("/shares", Method::GET).build()
    }

    pub(crate) fn blob_share_revoke(id: &str) -> Self {
        Self::builder("/shares", Method::DELETE)
            .json(json!({ "id": id }))
            .build()
    }

    pub(crate) fn blob_s3_credentials() -> Self {
        Self::builder("/s3/credentials", Method::GET).build()
    }
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use super::Endpoint;
    use crate::types::{BlobExpiry, UploadOptions};

    #[test]
    fn blob_list_with_neither_option_has_no_query_string() {
        let ep = Endpoint::blob_list(None, None);
        assert_eq!(ep.path, "/objects");
    }

    #[test]
    fn blob_list_with_prefix_only_omits_continuation_token() {
        let ep = Endpoint::blob_list(Some("images"), None);
        assert_eq!(ep.path, "/objects?prefix=images");
    }

    #[test]
    fn blob_list_with_token_only_omits_prefix() {
        let ep = Endpoint::blob_list(None, Some("abc123"));
        assert_eq!(ep.path, "/objects?continuationToken=abc123");
    }

    #[test]
    fn blob_list_with_both_options_joins_them() {
        let ep = Endpoint::blob_list(Some("images"), Some("abc123"));
        assert_eq!(ep.path, "/objects?prefix=images&continuationToken=abc123");
    }

    #[test]
    fn blob_upload_with_no_options_only_sends_name() {
        let ep =
            Endpoint::blob_upload("photo", &UploadOptions::default().into());
        assert_eq!(ep.path, "/objects?name=photo");
    }

    #[test]
    fn blob_upload_with_all_options_sends_every_query_param() {
        let opts = UploadOptions {
            prefix: Some("images".to_string()),
            expiry: Some(BlobExpiry::Hours(6)),
            security_hash: Some(true),
            auto_download: Some(false),
            ..Default::default()
        };
        let ep = Endpoint::blob_upload("photo", &opts.into());
        assert_eq!(
            ep.path,
            "/objects?name=photo&prefix=images&expire=6h\
             &security_hash=true&auto_download=false"
        );
    }

    #[test]
    fn blob_upload_sends_expiry_in_days() {
        let opts = UploadOptions {
            expiry: Some(BlobExpiry::Days(30)),
            ..Default::default()
        };
        let ep = Endpoint::blob_upload("photo", &opts.into());
        assert_eq!(ep.path, "/objects?name=photo&expire=30d");
    }

    #[test]
    fn blob_upload_still_sends_deprecated_expire_in_days() {
        let opts = UploadOptions {
            expire: Some(30),
            ..Default::default()
        };
        let ep = Endpoint::blob_upload("photo", &opts.into());
        assert_eq!(ep.path, "/objects?name=photo&expire=30d");
    }

    #[test]
    fn blob_upload_prefers_expiry_over_deprecated_expire() {
        let opts = UploadOptions {
            expire: Some(30),
            expiry: Some(BlobExpiry::Hours(12)),
            ..Default::default()
        };
        let ep = Endpoint::blob_upload("photo", &opts.into());
        assert_eq!(ep.path, "/objects?name=photo&expire=12h");
    }

    #[test]
    fn blob_delete_sends_object_name_as_json_body() {
        let ep = Endpoint::blob_delete("images/photo.png");
        assert_eq!(
            ep.json_body,
            Some(serde_json::json!({ "object": "images/photo.png" }))
        );
    }
}
