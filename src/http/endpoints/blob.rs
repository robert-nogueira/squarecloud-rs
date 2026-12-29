//! Blob Storage routes, under the client's `blob_base_url`. Not
//! registered for the contract tests: the OpenAPI spec covers the main API
//! only.

use std::borrow::Cow;

use reqwest::{
    Method,
    multipart::{Form, Part},
};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::{
    errors::{
        DeleteObjectsChunkedError, DeleteObjectsError, DeleteSharesError,
        GetAccountSettingsError, GetAccountStatsError, GetObjectsChunkedError,
        GetObjectsChunkedOpenError, GetObjectsDownloadError, GetObjectsError,
        GetObjectsInfoError, GetS3CredentialsError, GetSharesError,
        PatchObjectsChunkedError, PatchObjectsError, PostObjectsChunkedError,
        PostObjectsCopyError, PostObjectsError, PostSharesError,
        PostUploadTokensError, PutAccountSettingsError,
        PutObjectsChunkedError,
    },
    http::{
        NoData,
        endpoints::{Base, Body, Endpoint},
    },
    types::{
        BlobChunkPart, BlobChunkedStatus, BlobChunkedUpload,
        BlobCompletedUpload, BlobCopied, BlobCopy, BlobDeleteResult,
        BlobDownloadLink, BlobDownloadOptions, BlobListOptions, BlobObject,
        BlobObjectInfo, BlobObjectList, BlobOpenUpload, BlobPrefixRule,
        BlobRule, BlobS3Credentials, BlobShare, BlobShareInfo,
        BlobShareOptions, BlobStats, BlobUpdate, BlobUpdateResult,
        BlobUploadOptions, BlobUploadToken, BlobUploadTokenCreated,
    },
};

#[derive(Deserialize)]
pub(crate) struct UpdateResults {
    pub results: Vec<BlobUpdateResult>,
}

#[derive(Deserialize)]
pub(crate) struct OpenUploads {
    pub uploads: Vec<BlobOpenUpload>,
}

#[derive(Deserialize)]
pub(crate) struct Rules {
    pub rules: Vec<BlobPrefixRule>,
}

#[derive(Deserialize)]
pub(crate) struct Shares {
    pub shares: Vec<BlobShareInfo>,
}

/// `file_name` is sent as the part's file name, so pass it without
/// directories.
pub(crate) struct PostObjects<'a> {
    pub name: &'a str,
    pub file_name: &'a str,
    pub bytes: Cow<'static, [u8]>,
    pub options: &'a BlobUploadOptions,
}

impl Endpoint for PostObjects<'_> {
    type Data = BlobObject;
    type Error = PostObjectsError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/objects";

    fn path(&self) -> String {
        "/objects".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        let mut query = vec![("name", self.name.to_owned())];
        query.extend(self.options.query());
        query
    }

    fn body(self) -> Body {
        Body::Multipart(Form::new().part(
            "file",
            Part::bytes(self.bytes).file_name(self.file_name.to_owned()),
        ))
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct GetObjects<'a> {
    pub options: &'a BlobListOptions,
}

impl Endpoint for GetObjects<'_> {
    type Data = BlobObjectList;
    type Error = GetObjectsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/objects";

    fn path(&self) -> String {
        "/objects".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        let options = self.options;
        let mut query = Vec::new();
        if let Some(prefix) = &options.prefix {
            query.push(("prefix", prefix.clone()));
        }
        if options.folders {
            query.push(("delimiter", "/".to_owned()));
        }
        if let Some(private) = options.private {
            query.push(("private", private.to_string()));
        }
        if let Some(limit) = options.limit {
            query.push(("limit", limit.to_string()));
        }
        if let Some(cursor) = &options.cursor {
            query.push(("cursor", cursor.clone()));
        }
        query
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

/// [`GetObjects`] paged the older way, by `continuationToken`.
pub(crate) struct GetObjectsByToken<'a> {
    pub prefix: Option<&'a str>,
    pub continuation_token: Option<&'a str>,
}

impl Endpoint for GetObjectsByToken<'_> {
    type Data = BlobObjectList;
    type Error = GetObjectsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/objects";

    fn path(&self) -> String {
        "/objects".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        let mut query = Vec::new();
        if let Some(prefix) = self.prefix {
            query.push(("prefix", prefix.to_owned()));
        }
        if let Some(token) = self.continuation_token {
            query.push(("continuationToken", token.to_owned()));
        }
        query
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct DeleteObject<'a> {
    pub object: &'a str,
}

impl Endpoint for DeleteObject<'_> {
    type Data = NoData;
    type Error = DeleteObjectsError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/objects";

    fn path(&self) -> String {
        "/objects".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({ "object": self.object }))
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

/// Answers no result when every object was deleted.
pub(crate) struct DeleteObjects<'a> {
    pub objects: &'a [&'a str],
}

impl Endpoint for DeleteObjects<'_> {
    type Data = Option<BlobDeleteResult>;
    type Error = DeleteObjectsError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/objects";

    fn path(&self) -> String {
        "/objects".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({ "objects": self.objects }))
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct GetObjectsInfo<'a> {
    pub object: &'a str,
}

impl Endpoint for GetObjectsInfo<'_> {
    type Data = BlobObjectInfo;
    type Error = GetObjectsInfoError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/objects/info";

    fn path(&self) -> String {
        "/objects/info".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        vec![("object", self.object.to_owned())]
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

/// One object is sent as `object`, several as `objects`; `update` sends
/// only what it sets.
pub(crate) struct PatchObjects<'a> {
    pub objects: &'a [&'a str],
    pub update: BlobUpdate,
}

impl Endpoint for PatchObjects<'_> {
    type Data = UpdateResults;
    type Error = PatchObjectsError;
    const METHOD: Method = Method::PATCH;
    const PATH: &'static str = "/objects";

    fn path(&self) -> String {
        "/objects".to_owned()
    }

    fn body(self) -> Body {
        let update = self.update;
        let mut body = Map::new();
        match self.objects {
            [only] => body.insert("object".into(), (*only).into()),
            objects => body.insert("objects".into(), json!(objects)),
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
        Body::Json(Value::Object(body))
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct PostObjectsCopy<'a> {
    pub source: &'a str,
    pub to: BlobCopy,
}

impl Endpoint for PostObjectsCopy<'_> {
    type Data = BlobCopied;
    type Error = PostObjectsCopyError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/objects/copy";

    fn path(&self) -> String {
        "/objects/copy".to_owned()
    }

    fn body(self) -> Body {
        let to = self.to;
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
            "source": self.source,
            "destination": destination,
        });
        if to.move_source {
            body["move"] = true.into();
        }
        if to.overwrite {
            body["overwrite"] = true.into();
        }
        Body::Json(body)
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

/// Asks for the link itself (`redirect=false`) rather than a redirect.
pub(crate) struct GetObjectsDownload<'a> {
    pub object: &'a str,
    pub options: &'a BlobDownloadOptions,
}

impl Endpoint for GetObjectsDownload<'_> {
    type Data = BlobDownloadLink;
    type Error = GetObjectsDownloadError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/objects/download";

    fn path(&self) -> String {
        "/objects/download".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        let options = self.options;
        let mut query = vec![
            ("object", self.object.to_owned()),
            ("redirect", "false".to_owned()),
        ];
        if let Some(seconds) = options.expires_in {
            query.push(("expires", seconds.to_string()));
        }
        if let Some(disposition) = options.disposition {
            query.push(("disposition", disposition.as_str().to_owned()));
        }
        if let Some(name) = &options.filename {
            query.push(("filename", name.clone()));
        }
        query
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct GetAccountStats;

impl Endpoint for GetAccountStats {
    type Data = BlobStats;
    type Error = GetAccountStatsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/account/stats";

    fn path(&self) -> String {
        "/account/stats".to_owned()
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct PostObjectsChunked<'a> {
    pub name: &'a str,
    pub file_name: &'a str,
    pub options: &'a BlobUploadOptions,
}

impl Endpoint for PostObjectsChunked<'_> {
    type Data = BlobChunkedUpload;
    type Error = PostObjectsChunkedError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/objects/chunked";

    fn path(&self) -> String {
        "/objects/chunked".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        let mut query = vec![
            ("name", self.name.to_owned()),
            ("filename", self.file_name.to_owned()),
        ];
        query.extend(self.options.query());
        query
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct PutObjectsChunked<'a> {
    pub upload: &'a str,
    pub part: u32,
    pub bytes: Cow<'static, [u8]>,
}

impl Endpoint for PutObjectsChunked<'_> {
    type Data = BlobChunkPart;
    type Error = PutObjectsChunkedError;
    const METHOD: Method = Method::PUT;
    const PATH: &'static str = "/objects/chunked";

    fn path(&self) -> String {
        "/objects/chunked".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        vec![
            ("upload", self.upload.to_owned()),
            ("part", self.part.to_string()),
        ]
    }

    fn body(self) -> Body {
        Body::Bytes {
            content_type: "application/octet-stream",
            bytes: self.bytes,
        }
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct GetObjectsChunked<'a> {
    pub upload: &'a str,
}

impl Endpoint for GetObjectsChunked<'_> {
    type Data = BlobChunkedStatus;
    type Error = GetObjectsChunkedError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/objects/chunked";

    fn path(&self) -> String {
        "/objects/chunked".to_owned()
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        vec![("upload", self.upload.to_owned())]
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct PatchObjectsChunked<'a> {
    pub upload: &'a str,
}

impl Endpoint for PatchObjectsChunked<'_> {
    type Data = BlobCompletedUpload;
    type Error = PatchObjectsChunkedError;
    const METHOD: Method = Method::PATCH;
    const PATH: &'static str = "/objects/chunked";

    fn path(&self) -> String {
        "/objects/chunked".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({ "upload": self.upload }))
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct DeleteObjectsChunked<'a> {
    pub upload: &'a str,
}

impl Endpoint for DeleteObjectsChunked<'_> {
    type Data = NoData;
    type Error = DeleteObjectsChunkedError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/objects/chunked";

    fn path(&self) -> String {
        "/objects/chunked".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({ "upload": self.upload }))
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct GetObjectsChunkedOpen;

impl Endpoint for GetObjectsChunkedOpen {
    type Data = OpenUploads;
    type Error = GetObjectsChunkedOpenError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/objects/chunked/open";

    fn path(&self) -> String {
        "/objects/chunked/open".to_owned()
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct GetAccountSettings;

impl Endpoint for GetAccountSettings {
    type Data = Rules;
    type Error = GetAccountSettingsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/account/settings";

    fn path(&self) -> String {
        "/account/settings".to_owned()
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct PutAccountSettings<'a> {
    pub rules: &'a [BlobRule],
}

impl Endpoint for PutAccountSettings<'_> {
    type Data = Rules;
    type Error = PutAccountSettingsError;
    const METHOD: Method = Method::PUT;
    const PATH: &'static str = "/account/settings";

    fn path(&self) -> String {
        "/account/settings".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({ "rules": self.rules }))
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct PostUploadTokens<'a> {
    pub token: &'a BlobUploadToken,
}

impl Endpoint for PostUploadTokens<'_> {
    type Data = BlobUploadTokenCreated;
    type Error = PostUploadTokensError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/upload-tokens";

    fn path(&self) -> String {
        "/upload-tokens".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!(self.token))
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

/// Sends only the options that are set.
pub(crate) struct PostShares<'a> {
    pub object: &'a str,
    pub options: &'a BlobShareOptions,
}

impl Endpoint for PostShares<'_> {
    type Data = BlobShare;
    type Error = PostSharesError;
    const METHOD: Method = Method::POST;
    const PATH: &'static str = "/shares";

    fn path(&self) -> String {
        "/shares".to_owned()
    }

    fn body(self) -> Body {
        let options = self.options;
        let mut body = json!({ "object": self.object });
        if let Some(seconds) = options.expires_in {
            body["expires_in"] = seconds.into();
        }
        if let Some(downloads) = options.max_downloads {
            body["max_downloads"] = downloads.into();
        }
        if let Some(password) = &options.password {
            body["password"] = password.as_str().into();
        }
        Body::Json(body)
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct GetShares;

impl Endpoint for GetShares {
    type Data = Shares;
    type Error = GetSharesError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/shares";

    fn path(&self) -> String {
        "/shares".to_owned()
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct DeleteShares<'a> {
    pub id: &'a str,
}

impl Endpoint for DeleteShares<'_> {
    type Data = NoData;
    type Error = DeleteSharesError;
    const METHOD: Method = Method::DELETE;
    const PATH: &'static str = "/shares";

    fn path(&self) -> String {
        "/shares".to_owned()
    }

    fn body(self) -> Body {
        Body::Json(json!({ "id": self.id }))
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

pub(crate) struct GetS3Credentials;

impl Endpoint for GetS3Credentials {
    type Data = BlobS3Credentials;
    type Error = GetS3CredentialsError;
    const METHOD: Method = Method::GET;
    const PATH: &'static str = "/s3/credentials";

    fn path(&self) -> String {
        "/s3/credentials".to_owned()
    }

    fn base(&self) -> Base {
        Base::Blob
    }
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use serde_json::json;

    use super::{DeleteObject, GetObjectsByToken, PostObjects};
    use crate::{
        http::endpoints::{Body, Endpoint, url_of},
        types::{BlobExpiry, BlobUploadOptions, UploadOptions},
    };

    fn by_token(prefix: Option<&str>, token: Option<&str>) -> String {
        let endpoint = GetObjectsByToken {
            prefix,
            continuation_token: token,
        };
        url_of(&endpoint, "")
    }

    fn upload(options: UploadOptions) -> String {
        let options: BlobUploadOptions = options.into();
        let endpoint = PostObjects {
            name: "photo",
            file_name: "photo.png",
            bytes: (&b""[..]).into(),
            options: &options,
        };
        url_of(&endpoint, "")
    }

    #[test]
    fn blob_list_with_neither_option_has_no_query_string() {
        assert_eq!(by_token(None, None), "/objects");
    }

    #[test]
    fn blob_list_with_prefix_only_omits_continuation_token() {
        assert_eq!(by_token(Some("images"), None), "/objects?prefix=images");
    }

    #[test]
    fn blob_list_with_token_only_omits_prefix() {
        assert_eq!(
            by_token(None, Some("abc123")),
            "/objects?continuationToken=abc123"
        );
    }

    #[test]
    fn blob_list_with_both_options_joins_them() {
        assert_eq!(
            by_token(Some("images"), Some("abc123")),
            "/objects?prefix=images&continuationToken=abc123"
        );
    }

    #[test]
    fn blob_upload_with_no_options_only_sends_name() {
        assert_eq!(upload(UploadOptions::default()), "/objects?name=photo");
    }

    #[test]
    fn blob_upload_with_all_options_sends_every_query_param() {
        let options = UploadOptions {
            prefix: Some("images".to_string()),
            expiry: Some(BlobExpiry::Hours(6)),
            security_hash: Some(true),
            auto_download: Some(false),
            ..Default::default()
        };
        assert_eq!(
            upload(options),
            "/objects?name=photo&prefix=images&expire=6h\
             &security_hash=true&auto_download=false"
        );
    }

    #[test]
    fn blob_upload_sends_expiry_in_days() {
        let options = UploadOptions {
            expiry: Some(BlobExpiry::Days(30)),
            ..Default::default()
        };
        assert_eq!(upload(options), "/objects?name=photo&expire=30d");
    }

    #[test]
    fn blob_upload_still_sends_deprecated_expire_in_days() {
        let options = UploadOptions {
            expire: Some(30),
            ..Default::default()
        };
        assert_eq!(upload(options), "/objects?name=photo&expire=30d");
    }

    #[test]
    fn blob_upload_prefers_expiry_over_deprecated_expire() {
        let options = UploadOptions {
            expire: Some(30),
            expiry: Some(BlobExpiry::Hours(12)),
            ..Default::default()
        };
        assert_eq!(upload(options), "/objects?name=photo&expire=12h");
    }

    #[test]
    fn blob_delete_sends_object_name_as_json_body() {
        let endpoint = DeleteObject {
            object: "images/photo.png",
        };
        match endpoint.body() {
            Body::Json(body) => {
                assert_eq!(body, json!({ "object": "images/photo.png" }))
            }
            _ => panic!("expected a JSON body"),
        }
    }
}
