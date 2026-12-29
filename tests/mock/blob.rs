use serde_json::json;
use squarecloud::errors::{
    DeleteObjectsError, DeleteSharesError, PostObjectsCopyError,
    PostSharesError, PutAccountSettingsError, UploadLargeError,
};
use squarecloud::{
    ApiError, ServiceErrorCode,
    errors::BlobErrorCode,
    types::{
        BlobCopy, BlobDisposition, BlobDownloadOptions, BlobExpiry,
        BlobListOptions, BlobRetry, BlobRule, BlobShareOptions, BlobUpdate,
        BlobUploadOptions, BlobUploadToken,
    },
};
use wiremock::matchers::{
    body_bytes, body_json, body_string_contains, header, method, path,
    query_param,
};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn blob_upload_returns_object() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/objects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "pub/123/avatar.png",
                "name": "avatar.png",
                "prefix": "images",
                "size": 4096,
                "private": false,
                "url": "https://blob.squarecloud.app/avatar.png",
                "expires_at": "2026-12-01T00:00:00Z",
                "sha256": "5f70bf18a086007016e948b04aed3b82103a36bea41755b6cddfaf10ace3c6ef",
                "replaced": true
            }
        })))
        .mount(&server)
        .await;

    let result = client
        .blob()
        .upload_with(
            "avatar",
            "avatar.png",
            vec![0u8; 4096],
            BlobUploadOptions::new(),
        )
        .await
        .expect("upload() should succeed with mocked 200");

    assert_eq!(result.id, "pub/123/avatar.png");
    assert_eq!(result.name, "avatar.png");
    assert_eq!(result.prefix.as_deref(), Some("images"));
    assert_eq!(result.size, 4096);
    assert!(!result.private);
    assert!(result.expires_at.is_some());
    assert_eq!(result.sha256.len(), 64);
    assert!(result.replaced);
    assert_eq!(
        result.url.as_deref(),
        Some("https://blob.squarecloud.app/avatar.png")
    );
}

#[tokio::test]
async fn blob_upload_private_object_has_no_url() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/objects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "prv/123/draft.png",
                "name": "draft.png",
                "size": 4096,
                "private": true,
                "url": null,
                "sha256": "2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae",
                "replaced": false
            }
        })))
        .mount(&server)
        .await;

    let result = client
        .blob()
        .upload_with(
            "draft",
            "draft.png",
            vec![0u8; 4096],
            BlobUploadOptions::new(),
        )
        .await
        .expect("upload() should accept a null url");

    assert_eq!(result.id, "prv/123/draft.png");
    assert_eq!(result.name, "draft.png");
    assert!(result.private);
    assert_eq!(result.url, None);
    assert_eq!(result.prefix, None);
    assert_eq!(result.expires_at, None);
}

#[tokio::test]
async fn blob_list_returns_objects() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/objects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "objects": [
                    {
                        "id": "pub/123/images/a.png",
                        "size": 4096,
                        "created_at": "2026-07-08T00:00:00Z",
                        "private": false,
                        "url": "https://blob.squarecloud.dev/pub/123/images/a.png",
                        "etag": "\"9bb58f26192e4ba00f01e2e7b136bbd8\""
                    },
                    {
                        "id": "prv/123/images/b.png",
                        "size": 512,
                        "created_at": "2026-07-08T00:00:00Z",
                        "expires_at": "2026-08-08T00:00:00Z",
                        "private": true,
                        "url": null,
                        "etag": "\"4a2f0b1c9d8e7f6a5b4c3d2e1f0a9b8c\""
                    }
                ]
            }
        })))
        .mount(&server)
        .await;

    let result = client
        .blob()
        .list(None, None)
        .await
        .expect("list() should succeed with mocked 200");

    assert_eq!(result.objects.len(), 2);
    let (public, private) = (&result.objects[0], &result.objects[1]);
    assert_eq!(public.id, "pub/123/images/a.png");
    assert!(!public.private);
    assert!(public.url.is_some());
    assert_eq!(public.expires_at, None);
    assert!(private.private);
    assert_eq!(private.url, None);
    assert!(private.expires_at.is_some());
    assert!(!private.etag.is_empty());
    assert!(result.continuation_token.is_none());
}

#[tokio::test]
async fn blob_list_with_continuation_token() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/objects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "objects": [],
                "continuationToken": "next-page-token"
            }
        })))
        .mount(&server)
        .await;

    let result = client
        .blob()
        .list(Some("images"), None)
        .await
        .expect("list(prefix) should succeed with mocked 200");

    assert!(result.objects.is_empty());
    assert_eq!(
        result.continuation_token.as_deref(),
        Some("next-page-token")
    );
}

#[tokio::test]
async fn blob_delete_returns_true() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/objects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;

    let result = client
        .blob()
        .delete("obj-abc123")
        .await
        .expect("delete() should return true with mocked 200");

    assert!(result);
}

#[tokio::test]
async fn blob_delete_object_not_found_returns_error() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/objects"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "status": "error",
            "code": "OBJECT_NOT_FOUND"
        })))
        .mount(&server)
        .await;

    let err = client
        .blob()
        .delete("nonexistent-object")
        .await
        .expect_err("delete() should fail with OBJECT_NOT_FOUND");

    assert!(
        matches!(
            err,
            squarecloud::ApiError::Service {
                code: DeleteObjectsError::ObjectNotFound
            }
        ),
        "unexpected error: {err:?}"
    );
}

#[tokio::test]
async fn blob_stats_returns_stats() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/account/stats"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "usage": { "objects": 42, "storage": 1048576 },
                "plan": { "included": 10737418240u64 },
                "billing": {
                    "extraStorage": 0,
                    "storagePrice": 0.0,
                    "objectsPrice": 0.0,
                    "totalEstimate": 0.0
                },
                "month": { "days": 24, "average_storage": 3006477107u64 }
            }
        })))
        .mount(&server)
        .await;

    let stats = client
        .blob()
        .stats()
        .await
        .expect("stats() should succeed with mocked 200");

    assert_eq!(stats.usage.objects, 42);
    assert_eq!(stats.usage.storage, 1048576);
    assert_eq!(stats.plan.included, 10737418240);
    assert_eq!(stats.billing.total_estimate, 0.0);
    let month = stats.month.expect("month is present in the fixture");
    assert_eq!(month.days, 24);
    assert_eq!(month.average_storage, 3006477107.0);
}

#[tokio::test]
async fn blob_upload_sends_the_file_name_with_its_extension() {
    let (client, server) = crate::mock_client().await;
    // The API takes the stored extension from the multipart filename.
    Mock::given(method("POST"))
        .and(path("/objects"))
        .and(query_param("name", "reads"))
        .and(body_string_contains(r#"filename="reads.fastq.gz""#))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "pub/123/reads.fastq.gz",
                "name": "reads",
                "size": 512,
                "private": false,
                "url": "https://blob.squarecloud.dev/pub/123/reads.fastq.gz",
                "sha256": "5f70bf18a086007016e948b04aed3b82103a36bea41755b6cddfaf10ace3c6ef",
                "replaced": false
            }
        })))
        .mount(&server)
        .await;

    let object = client
        .blob()
        .upload_with(
            "reads",
            "reads.fastq.gz",
            vec![0u8; 512],
            BlobUploadOptions::new(),
        )
        .await
        .expect("upload() should send the file name");
    assert_eq!(object.id, "pub/123/reads.fastq.gz");
}

// The deprecated upload() still maps UploadOptions onto the query.
#[tokio::test]
#[allow(deprecated)]
async fn blob_upload_sends_expiry_in_the_query() {
    use squarecloud::types::{BlobExpiry, UploadOptions};

    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/objects"))
        .and(query_param("expire", "6h"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "pub/123/tmp.txt",
                "name": "tmp",
                "size": 512,
                "private": false,
                "url": "https://blob.squarecloud.dev/pub/123/tmp.txt",
                "expires_at": "2026-10-21T06:00:00Z",
                "sha256": "5f70bf18a086007016e948b04aed3b82103a36bea41755b6cddfaf10ace3c6ef",
                "replaced": false
            }
        })))
        .mount(&server)
        .await;

    let object = client
        .blob()
        .upload(
            "tmp",
            "tmp.txt",
            vec![0u8; 512],
            UploadOptions {
                expiry: Some(BlobExpiry::Hours(6)),
                ..Default::default()
            },
        )
        .await
        .expect("upload() should send the expiry");
    assert!(object.expires_at.is_some());
}

fn uploaded(id: &str) -> serde_json::Value {
    json!({
        "status": "success",
        "response": {
            "id": id, "name": "a", "size": 512, "private": true, "url": null,
            "sha256": "5f70bf18a086007016e948b04aed3b82103a36bea41755b6cddfaf10ace3c6ef",
            "replaced": false
        }
    })
}

#[tokio::test]
async fn blob_upload_with_sends_every_option() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/objects"))
        .and(query_param("name", "invoice"))
        .and(query_param("prefix", "invoices/2026"))
        .and(query_param("private", "true"))
        .and(query_param("expire", "30d"))
        .and(query_param("security_hash", "true"))
        .and(query_param("overwrite", "false"))
        .and(query_param("disposition", "attachment"))
        .and(query_param("auto_download", "true"))
        .and(query_param("cache_control", "max-age=86400"))
        .and(query_param(
            "metadata",
            r#"{"customer":"42","plan":"pro x"}"#,
        ))
        .and(query_param("checksum_sha256", "ab12"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(uploaded("prv/1/invoices/2026/invoice_x.pdf")),
        )
        .expect(1)
        .mount(&server)
        .await;

    let options = BlobUploadOptions::new()
        .prefix("invoices/2026")
        .private(true)
        .expiry(BlobExpiry::Days(30))
        .security_hash(true)
        .overwrite(false)
        .disposition(BlobDisposition::Attachment)
        .auto_download(true)
        .cache_control("max-age=86400")
        .metadata("plan", "pro x")
        .metadata("customer", "42")
        .checksum_sha256("ab12");
    let object = client
        .blob()
        .upload_with("invoice", "invoice.pdf", vec![0u8; 512], options)
        .await
        .expect("upload_with() should send every option");
    assert!(object.private);
}

#[tokio::test]
async fn blob_list_with_sends_filters_and_reads_folders() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/objects"))
        .and(query_param("prefix", "images/"))
        .and(query_param("delimiter", "/"))
        .and(query_param("private", "false"))
        .and(query_param("limit", "100"))
        .and(query_param("cursor", "next+page"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "objects": [], "folders": ["images/icons/"] }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let page = client
        .blob()
        .list_with(
            BlobListOptions::new()
                .prefix("images/")
                .folders()
                .private(false)
                .limit(100)
                .cursor("next+page"),
        )
        .await
        .expect("list_with() should send every filter");
    assert_eq!(page.folders, ["images/icons/"]);
    assert!(page.continuation_token.is_none());
}

#[tokio::test]
async fn blob_delete_many_reads_the_batch_result() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/objects"))
        .and(body_json(json!({ "objects": ["pub/1/a.png", "pub/1/b.png", "pub/1/c.png"] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "deleted": ["pub/1/a.png"],
                "not_found": ["pub/1/b.png"],
                "failed": [{ "id": "pub/1/c.png", "code": "OBJECT_BUSY" }]
            }
        })))
        .mount(&server)
        .await;

    let result = client
        .blob()
        .delete_many(&["pub/1/a.png", "pub/1/b.png", "pub/1/c.png"])
        .await
        .expect("delete_many() should decode the batch");
    assert_eq!(result.deleted, ["pub/1/a.png"]);
    assert_eq!(result.not_found, ["pub/1/b.png"]);
    assert_eq!(result.failed[0].id, "pub/1/c.png");
    assert_eq!(result.failed[0].code, BlobErrorCode::ObjectBusy);
    assert!(result.failed[0].code.is_retryable());
}

#[tokio::test]
async fn blob_delete_many_with_one_id_fills_the_result() {
    let (client, server) = crate::mock_client().await;
    // A repeated id is sent once and gets the single-id answer.
    Mock::given(method("DELETE"))
        .and(path("/objects"))
        .and(body_json(json!({ "objects": ["pub/1/gone.png"] })))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "status": "error", "code": "OBJECT_NOT_FOUND"
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/objects"))
        .and(body_json(json!({ "objects": ["pub/1/a.png"] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/objects"))
        .and(body_json(json!({ "objects": ["bad"] })))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "status": "error", "code": "INVALID_OBJECT"
        })))
        .mount(&server)
        .await;

    let blob = client.blob();
    let deleted = blob.delete_many(&["pub/1/a.png"]).await.expect("deleted");
    assert_eq!(deleted.deleted, ["pub/1/a.png"]);
    assert!(deleted.not_found.is_empty());
    let missing = blob
        .delete_many(&["pub/1/gone.png", "pub/1/gone.png"])
        .await
        .expect("missing");
    assert_eq!(missing.not_found, ["pub/1/gone.png"]);
    assert!(missing.deleted.is_empty());
    // Any other error still fails the call.
    match blob.delete_many(&["bad"]).await {
        Err(ApiError::Service {
            code: DeleteObjectsError::InvalidObject,
        }) => {}
        other => panic!("expected InvalidObject, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_info_reads_headers_and_metadata() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/objects/info"))
        .and(query_param("object", "pub/1/images/logo.png"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "pub/1/images/logo.png", "size": 416230,
                "content_type": "image/png", "etag": "\"9bb5\"",
                "created_at": "2026-09-25T12:00:00.000Z", "expires_at": null,
                "private": false, "url": "https://blob.squarecloud.dev/pub/1/images/logo.png",
                "cache_control": "public, max-age=31536000, immutable",
                "content_disposition": null, "original_name": "logo.png",
                "metadata": { "campaign": "spring" }
            }
        })))
        .mount(&server)
        .await;

    let info = client
        .blob()
        .info("pub/1/images/logo.png")
        .await
        .expect("info() should decode");
    assert_eq!(info.content_type, "image/png");
    assert_eq!(info.expires_at, None);
    assert_eq!(info.content_disposition, None);
    assert_eq!(info.original_name.as_deref(), Some("logo.png"));
    assert_eq!(info.metadata["campaign"], "spring");
}

#[tokio::test]
async fn blob_update_one_object_sends_object_and_the_changes() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PATCH"))
        .and(path("/objects"))
        .and(body_json(json!({
            "object": "pub/1/q3.pdf",
            "private": true,
            "expire": "7d",
            "cache_control": "max-age=3600",
            "disposition": "inline",
            "metadata": { "campaign": "spring", "draft": null }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "results": [{
                "object": "pub/1/q3.pdf", "ok": true, "changed": true,
                "id": "prv/1/q3.pdf", "private": true, "url": null,
                "size": 88412, "expires_at": "2026-12-24T00:00:00Z"
            }]}
        })))
        .mount(&server)
        .await;

    let update = BlobUpdate::new()
        .private(true)
        .expiry(BlobExpiry::Days(7))
        .cache_control("max-age=3600")
        .disposition(BlobDisposition::Inline)
        .metadata("campaign", "spring")
        .remove_metadata("draft");
    let results = client
        .blob()
        .update(&["pub/1/q3.pdf"], update)
        .await
        .expect("update() should send the changes");
    assert!(results[0].ok && results[0].changed);
    assert_eq!(results[0].id.as_deref(), Some("prv/1/q3.pdf"));
}

#[tokio::test]
async fn blob_update_many_sends_nulls_and_reads_failures() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PATCH"))
        .and(path("/objects"))
        .and(body_json(json!({
            "objects": ["pub/1/a.png", "pub/1/b.png"],
            "expire": null,
            "cache_control": null,
            "disposition": null,
            "metadata": null
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "results": [
                { "object": "pub/1/a.png", "ok": true, "changed": false,
                  "id": "pub/1/a.png", "private": false,
                  "url": "https://blob.squarecloud.dev/pub/1/a.png",
                  "size": 1, "expires_at": null },
                { "object": "pub/1/b.png", "ok": false, "code": "OBJECT_NOT_FOUND" }
            ]}
        })))
        .mount(&server)
        .await;

    let update = BlobUpdate::new()
        .no_expiry()
        .default_cache()
        .no_disposition()
        .clear_metadata();
    let results = client
        .blob()
        .update(&["pub/1/a.png", "pub/1/b.png"], update)
        .await
        .expect("update() should send the nulls");
    assert!(results[0].ok);
    assert!(!results[1].ok);
    assert_eq!(results[1].code, Some(BlobErrorCode::ObjectNotFound));
    assert_eq!(results[1].id, None);
}

#[tokio::test]
async fn blob_copy_sends_the_destination() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/objects/copy"))
        .and(body_json(json!({
            "source": "pub/1/uploads/IMG_2041.png",
            "destination": {
                "name": "cover", "prefix": "posts/launch", "private": false,
                "expire": null, "security_hash": false
            },
            "move": true,
            "overwrite": true
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "pub/1/posts/launch/cover.png", "private": false,
                "url": "https://blob.squarecloud.dev/pub/1/posts/launch/cover.png",
                "size": 416230, "source": "pub/1/uploads/IMG_2041.png",
                "moved": true, "replaced": false
            }
        })))
        .mount(&server)
        .await;

    let copy = BlobCopy::to("cover")
        .prefix("posts/launch")
        .private(false)
        .no_expiry()
        .security_hash(false)
        .move_source()
        .overwrite();
    let copied = client
        .blob()
        .copy("pub/1/uploads/IMG_2041.png", copy)
        .await
        .expect("copy() should send the destination");
    assert!(copied.moved);
    assert_eq!(copied.expires_at, None);
}

#[tokio::test]
async fn blob_copy_sends_only_the_name_by_default() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/objects/copy"))
        .and(body_json(json!({
            "source": "pub/1/a.png",
            "destination": { "name": "b", "expire": "6h" }
        })))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "status": "error", "code": "OBJECT_ALREADY_EXISTS"
        })))
        .mount(&server)
        .await;

    match client
        .blob()
        .copy(
            "pub/1/a.png",
            BlobCopy::to("b").expiry(BlobExpiry::Hours(6)),
        )
        .await
    {
        Err(ApiError::Service {
            code: PostObjectsCopyError::ObjectAlreadyExists,
        }) => {}
        other => panic!("expected ObjectAlreadyExists, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_download_url_never_follows_the_redirect() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/objects/download"))
        .and(query_param("object", "prv/1/invoices/2026-09.pdf"))
        .and(query_param("redirect", "false"))
        .and(query_param("expires", "600"))
        .and(query_param("disposition", "attachment"))
        .and(query_param("filename", "Invoice September.pdf"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "url": "https://files.squarecloud.dev/d/Rb7n",
                "expires_at": "2026-09-25T12:10:00.000Z",
                "private": true, "size": 88412,
                "content_type": "application/pdf"
            }
        })))
        .mount(&server)
        .await;

    let link = client
        .blob()
        .download_url(
            "prv/1/invoices/2026-09.pdf",
            BlobDownloadOptions::new()
                .expires_in(600)
                .disposition(BlobDisposition::Attachment)
                .filename("Invoice September.pdf"),
        )
        .await
        .expect("download_url() should ask for JSON");
    assert!(link.url.starts_with("https://files.squarecloud.dev/d/"));
    assert!(link.expires_at.is_some());
}

#[tokio::test]
async fn blob_stats_reads_overage_daily_and_downloads() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/account/stats"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "usage": { "objects": 1284, "storage": 4500000000u64 },
                "plan": { "included": 2000000000u64,
                          "legacy": { "included": 5000000000u64, "until": null } },
                "overage": { "enabled": true, "cap": 10000000000u64,
                             "suspended": false, "limit": 12000000000u64, "max_gb": null },
                "billing": {
                    "extraStorage": 2500000000u64, "billable": 2435483871u64,
                    "storagePrice": 0.6, "objectsPrice": 0, "totalEstimate": 0.6,
                    "pricePerGB": 0.2, "tierGB": 1000, "tierPricePerGB": 0.15,
                    "minimum": 10
                },
                "month": { "days": 2, "average_storage": 3833333333u64, "daily": [
                    { "day": "2026-12-01", "storage": 3000000000u64, "billable": 1000000000u64 },
                    { "day": "2026-12-02", "storage": 4000000000u64, "billable": 2000000000u64 }
                ]},
                "downloads": { "bytes": 1250000000u64, "count": 312,
                               "limit_bytes": 13500000000u64, "limit_count": 50000,
                               "resets_at": "2026-12-03T00:00:00.000Z" }
            }
        })))
        .mount(&server)
        .await;

    let stats = client.blob().stats().await.expect("stats() should decode");
    let legacy = stats.plan.legacy.expect("legacy quota in the fixture");
    assert_eq!((legacy.included, legacy.until), (5_000_000_000, None));
    let overage = stats.overage.expect("overage in the fixture");
    assert!(overage.enabled && !overage.suspended);
    assert_eq!(overage.max_gb, None);
    assert_eq!(stats.billing.price_per_gb, Some(0.2));
    assert_eq!(stats.billing.tier_gb, Some(1000.0));
    assert_eq!(stats.billing.tier_price_per_gb, Some(0.15));
    assert_eq!(stats.billing.minimum, Some(10.0));
    assert_eq!(stats.billing.billable, Some(2_435_483_871));
    let month = stats.month.expect("month in the fixture");
    assert_eq!(month.daily[1].day.to_string(), "2026-12-02");
    assert_eq!(month.daily[1].billable, 2_000_000_000);
    let downloads = stats.downloads.expect("downloads in the fixture");
    assert_eq!((downloads.count, downloads.limit_count), (312, 50_000));
}

/// 600 bytes, sent in parts of 256, 256 and 88 bytes.
fn data() -> Vec<u8> {
    (0..600u32).map(|i| (i % 251) as u8).collect()
}

/// The default retries, without the waits.
fn quick_retry() -> BlobRetry {
    BlobRetry::new().delay(std::time::Duration::ZERO)
}

/// Mounts the init reply (with `max_size`-byte parts and `max_object`
/// bytes at most) and accepts every part.
async fn mount_started_and_parts(
    server: &wiremock::MockServer,
    max_size: u64,
    max_object: u64,
) {
    let mut started = chunked_started(max_size);
    started["response"]["chunk"]["max_object_size"] = max_object.into();
    Mock::given(method("POST"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200).set_body_json(started))
        .mount(server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/objects/chunked"))
        .respond_with(part_stored(1, max_size))
        .mount(server)
        .await;
}

fn completed(parts: u32) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "status": "success",
        "response": { "id": "prv/1/x.bin", "private": true, "url": null,
                      "size": 10, "parts": parts }
    }))
}

/// The init reply, with tiny part limits so a test can send several parts.
fn chunked_started(max_size: u64) -> serde_json::Value {
    json!({
        "status": "success",
        "response": {
            "upload": "Zk3p.q2Ws", "id": "prv/1/genomics/dataset_x.fastq.gz",
            "private": true, "url": null, "name": "dataset", "prefix": "genomics",
            "chunk": { "min_size": 1, "max_size": max_size, "max_parts": 2048,
                       "max_object_size": 10737418240u64 }
        }
    })
}

fn part_stored(part: u32, size: u64) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "status": "success",
        "response": { "part": part, "size": size, "etag": "\"9bb5\"" }
    }))
}

#[tokio::test]
async fn blob_start_chunked_sends_the_file_name_and_options() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/objects/chunked"))
        .and(query_param("name", "dataset"))
        .and(query_param("filename", "reads.fastq.gz"))
        .and(query_param("prefix", "genomics"))
        .and(query_param("private", "true"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(chunked_started(33554432)),
        )
        .mount(&server)
        .await;

    let started = client
        .blob()
        .start_chunked(
            "dataset",
            "./data/reads.fastq.gz",
            BlobUploadOptions::new().prefix("genomics").private(true),
        )
        .await
        .expect("start_chunked() should decode the token and limits");
    assert_eq!(started.upload, "Zk3p.q2Ws");
    assert_eq!(started.chunk.max_parts, 2048);
    assert_eq!(started.url, None);
}

#[tokio::test]
async fn blob_chunked_routes_send_the_token() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PUT"))
        .and(path("/objects/chunked"))
        .and(query_param("upload", "Zk3p.q2Ws"))
        .and(query_param("part", "2"))
        .and(header("content-type", "application/octet-stream"))
        .and(body_bytes(b"raw part".to_vec()))
        .respond_with(part_stored(2, 8))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/objects/chunked"))
        .and(query_param("upload", "Zk3p.q2Ws"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "prv/1/x.bin",
                "parts": [{ "part": 2, "size": 8, "etag": "\"9bb5\"" }],
                "next_part": 1, "size_so_far": 8
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .and(body_json(json!({ "upload": "Zk3p.q2Ws" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "id": "prv/1/x.bin", "private": true, "url": null,
                          "size": 2147483648u64, "parts": 128 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/objects/chunked"))
        .and(body_json(json!({ "upload": "Zk3p.q2Ws" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/objects/chunked/open"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "uploads": [{
                "id": "prv/1/x.bin", "initiated": "2026-09-25T12:00:00.000Z",
                "upload": "Zk3p.q2Ws"
            }]}
        })))
        .mount(&server)
        .await;

    let blob = client.blob();
    let part = blob
        .upload_part("Zk3p.q2Ws", 2, b"raw part".as_slice())
        .await
        .expect("upload_part() should send raw bytes");
    assert_eq!((part.part, part.size), (2, 8));
    let status = blob.chunked_status("Zk3p.q2Ws").await.expect("status");
    assert_eq!((status.next_part, status.size_so_far), (1, 8));
    let done = blob.complete_chunked("Zk3p.q2Ws").await.expect("complete");
    assert_eq!((done.size, done.parts), (2_147_483_648, 128));
    assert!(blob.abort_chunked("Zk3p.q2Ws").await.expect("abort"));
    let open = blob.open_uploads().await.expect("open_uploads");
    assert_eq!(open[0].upload, "Zk3p.q2Ws");
}

#[tokio::test]
async fn blob_upload_large_sends_every_part_then_completes() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/objects/chunked"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(chunked_started(256)),
        )
        .mount(&server)
        .await;
    // 10 bytes with 4-byte parts: 4 + 4 + 2.
    for (part, bytes) in [
        (1, data()[..256].to_vec()),
        (2, data()[256..512].to_vec()),
        (3, data()[512..].to_vec()),
    ] {
        Mock::given(method("PUT"))
            .and(path("/objects/chunked"))
            .and(query_param("part", part.to_string()))
            .and(body_bytes(bytes.clone()))
            .respond_with(part_stored(part, bytes.len() as u64))
            .expect(1)
            .mount(&server)
            .await;
    }
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "id": "prv/1/x.bin", "private": true, "url": null,
                          "size": 10, "parts": 3 }
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let done = client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
        .expect("upload_large() should send 3 parts and complete");
    assert_eq!(done.parts, 3);
}

#[tokio::test]
async fn blob_upload_large_aborts_when_a_part_fails() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/objects/chunked"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(chunked_started(256)),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/objects/chunked"))
        .and(query_param("part", "1"))
        .respond_with(part_stored(1, 256))
        .mount(&server)
        .await;
    // Retried 3 times, then the upload is aborted.
    Mock::given(method("PUT"))
        .and(path("/objects/chunked"))
        .and(query_param("part", "2"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "status": "error", "code": "UPLOAD_FAILED"
        })))
        .expect(4)
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;
    // The abort keeps failing too (retried 3 times); the part's error is
    // still the one returned.
    Mock::given(method("DELETE"))
        .and(path("/objects/chunked"))
        .and(body_json(json!({ "upload": "Zk3p.q2Ws" })))
        .respond_with(ResponseTemplate::new(503).set_body_string("down"))
        .expect(4)
        .mount(&server)
        .await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
    {
        Err(ApiError::Service {
            code: UploadLargeError::UploadFailed,
        }) => {}
        other => panic!("expected UploadFailed, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_upload_large_retries_a_part_that_fails_once() {
    let (client, server) = crate::mock_client().await;
    // Mounted first, so it answers the first PUT of part 2 only.
    Mock::given(method("PUT"))
        .and(path("/objects/chunked"))
        .and(query_param("part", "2"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({
            "status": "error", "code": "RATE_LIMITED"
        })))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(completed(3))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let done = client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
        .expect("the part should pass on the retry");
    assert_eq!(done.parts, 3);
}

#[tokio::test]
async fn blob_upload_large_does_not_retry_a_lasting_part_error() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PUT"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(413).set_body_json(json!({
            "status": "error", "code": "CHUNK_TOO_LARGE"
        })))
        .expect(1)
        .mount(&server)
        .await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("DELETE"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .expect(1)
        .mount(&server)
        .await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
    {
        Err(ApiError::Service {
            code: UploadLargeError::ChunkTooLarge,
        }) => {}
        other => panic!("expected ChunkTooLarge, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_upload_large_keeps_the_upload_open_when_completing_fails() {
    let (client, server) = crate::mock_client().await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "status": "error", "code": "STORAGE_QUOTA_EXCEEDED"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
    {
        Err(ApiError::Service {
            code: UploadLargeError::StorageQuotaExceeded,
        }) => {}
        other => panic!("expected StorageQuotaExceeded, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_upload_large_retries_completing_while_storage_is_down() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(503).set_body_json(json!({
            "status": "error", "code": "PRIVATE_STORAGE_UNAVAILABLE"
        })))
        .up_to_n_times(2)
        .expect(2)
        .mount(&server)
        .await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(completed(3))
        .expect(1)
        .mount(&server)
        .await;

    let done = client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
        .expect("completing should pass on the third attempt");
    assert_eq!(done.parts, 3);
}

#[tokio::test]
async fn blob_upload_large_reads_back_an_object_whose_reply_was_lost() {
    let (client, server) = crate::mock_client().await;
    // A reply that does not decode stands for one lost on the way.
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{trunc"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "status": "error", "code": "UPLOAD_NOT_FOUND"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/objects/info"))
        .and(query_param("object", "prv/1/genomics/dataset_x.fastq.gz"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "prv/1/genomics/dataset_x.fastq.gz", "size": 600,
                "content_type": "application/gzip", "etag": "\"e1\"",
                "created_at": jiff::Timestamp::now().to_string(), "expires_at": null,
                "private": true, "url": null, "metadata": {}
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let done = client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
        .expect("the stored object should be read back");
    assert_eq!(done.id, "prv/1/genomics/dataset_x.fastq.gz");
    assert_eq!((done.size, done.parts), (600, 3));
}

#[tokio::test]
async fn blob_upload_large_reports_a_lost_reply_while_the_upload_is_open() {
    let (client, server) = crate::mock_client().await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{trunc"))
        .expect(1)
        .mount(&server)
        .await;
    // Still open: the completion never reached the server.
    Mock::given(method("GET"))
        .and(path("/objects/chunked"))
        .and(query_param("upload", "Zk3p.q2Ws"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "id": "prv/1/x.bin", "parts": [],
                          "next_part": 1, "size_so_far": 600 }
        })))
        .expect(1)
        .mount(&server)
        .await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            BlobRetry::none(),
        )
        .await
    {
        Err(ApiError::Transport(_)) => {}
        other => panic!("expected a transport error, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_upload_large_refuses_bytes_over_the_limit_before_sending() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PUT"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;
    mount_started_and_parts(&server, 256, 9).await;
    Mock::given(method("DELETE"))
        .and(path("/objects/chunked"))
        .and(body_json(json!({ "upload": "Zk3p.q2Ws" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .expect(1)
        .mount(&server)
        .await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
    {
        Err(ApiError::Service {
            code: UploadLargeError::FileTooLarge,
        }) => {}
        other => panic!("expected FileTooLarge, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_upload_large_reports_upload_not_found_when_the_object_is_missing()
 {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{trunc"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "status": "error", "code": "UPLOAD_NOT_FOUND"
        })))
        .mount(&server)
        .await;
    // The upload expired meanwhile: there is no object to read back.
    Mock::given(method("GET"))
        .and(path("/objects/info"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "status": "error", "code": "OBJECT_NOT_FOUND"
        })))
        .mount(&server)
        .await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
    {
        Err(ApiError::Service {
            code: UploadLargeError::UploadNotFound,
        }) => {}
        other => panic!("expected UploadNotFound, got {other:?}"),
    }
}

/// Mounts the read-back of the stored object, with `size` bytes.
async fn mount_info(server: &wiremock::MockServer, size: u64) {
    mount_info_created(server, size, jiff::Timestamp::now()).await;
}

/// Mounts the read-back of an object of `size` bytes created at `created`.
async fn mount_info_created(
    server: &wiremock::MockServer,
    size: u64,
    created: jiff::Timestamp,
) {
    Mock::given(method("GET"))
        .and(path("/objects/info"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "prv/1/genomics/dataset_x.fastq.gz", "size": size,
                "content_type": "application/gzip", "etag": "\"e1\"",
                "created_at": created.to_string(), "expires_at": null,
                "private": true, "url": null, "metadata": {}
            }
        })))
        .mount(server)
        .await;
}

/// Mounts a completion that always fails with `status`, and a status check
/// that finds the upload gone.
async fn mount_lost_completion(server: &wiremock::MockServer, status: u16) {
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(status).set_body_string("gateway"))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/objects/chunked"))
        .and(query_param("upload", "Zk3p.q2Ws"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "status": "error", "code": "UPLOAD_NOT_FOUND"
        })))
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn blob_upload_large_refuses_small_input_without_opening() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    for bytes in [&[][..], &[0; 511][..]] {
        match client
            .blob()
            .upload_large(
                "x",
                "x.bin",
                bytes,
                BlobUploadOptions::new(),
                quick_retry(),
            )
            .await
        {
            Err(ApiError::Service {
                code: UploadLargeError::FileTooSmall,
            }) => {}
            other => panic!("expected FileTooSmall, got {other:?}"),
        }
    }
}

#[tokio::test]
async fn blob_upload_large_retries_a_gateway_error_on_a_part() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PUT"))
        .and(path("/objects/chunked"))
        .and(query_param("part", "1"))
        .respond_with(
            ResponseTemplate::new(502).set_body_string("bad gateway"),
        )
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(completed(3))
        .mount(&server)
        .await;

    let done = client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
        .expect("the part should pass after the 502");
    assert_eq!(done.parts, 3);
}

#[tokio::test]
async fn blob_upload_large_retries_the_abort() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PUT"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(413).set_body_json(json!({
            "status": "error", "code": "CHUNK_TOO_LARGE"
        })))
        .mount(&server)
        .await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("DELETE"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({
            "status": "error", "code": "RATE_LIMITED"
        })))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let result = client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn blob_upload_large_checks_a_gateway_timeout_on_completion() {
    let (client, server) = crate::mock_client().await;
    mount_started_and_parts(&server, 256, 1_000).await;
    mount_lost_completion(&server, 504).await;
    mount_info(&server, 600).await;

    let done = client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            BlobRetry::none(),
        )
        .await
        .expect("the status check should find the object stored");
    assert_eq!((done.size, done.parts), (600, 3));
}

#[tokio::test]
async fn blob_upload_large_does_not_take_an_older_object_for_this_upload() {
    let (client, server) = crate::mock_client().await;
    mount_started_and_parts(&server, 256, 1_000).await;
    mount_lost_completion(&server, 504).await;
    // Same id, but not the 600 bytes just sent.
    mount_info(&server, 42).await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            BlobRetry::none(),
        )
        .await
    {
        Err(ApiError::Service {
            code: UploadLargeError::UploadNotFound,
        }) => {}
        other => panic!("expected UploadNotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_upload_large_returns_a_failed_read_back_as_is() {
    let (client, server) = crate::mock_client().await;
    mount_started_and_parts(&server, 256, 1_000).await;
    mount_lost_completion(&server, 504).await;
    Mock::given(method("GET"))
        .and(path("/objects/info"))
        .respond_with(ResponseTemplate::new(500).set_body_string("oops"))
        .mount(&server)
        .await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            BlobRetry::none(),
        )
        .await
    {
        Err(ApiError::Http { status: 500, .. }) => {}
        other => panic!("expected the read-back's HTTP 500, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_upload_large_keeps_the_upload_when_storage_stays_down() {
    let (client, server) = crate::mock_client().await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(503).set_body_json(json!({
            "status": "error", "code": "PRIVATE_STORAGE_UNAVAILABLE"
        })))
        .expect(4)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
    {
        Err(ApiError::Service {
            code: UploadLargeError::PrivateStorageUnavailable,
        }) => {}
        other => panic!("expected PrivateStorageUnavailable, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_upload_large_reads_back_after_a_server_error_on_completion() {
    let (client, server) = crate::mock_client().await;
    // The 500 came after the object was assembled.
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "status": "error", "code": "UPLOAD_FAILED"
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    mount_started_and_parts(&server, 256, 1_000).await;
    Mock::given(method("PATCH"))
        .and(path("/objects/chunked"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "status": "error", "code": "UPLOAD_NOT_FOUND"
        })))
        .mount(&server)
        .await;
    mount_info(&server, 600).await;

    let done = client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            quick_retry(),
        )
        .await
        .expect("the stored object should be read back");
    assert_eq!(done.size, 600);
}

#[tokio::test]
async fn blob_upload_large_does_not_take_an_older_object_of_the_same_size() {
    let (client, server) = crate::mock_client().await;
    mount_started_and_parts(&server, 256, 1_000).await;
    mount_lost_completion(&server, 504).await;
    let yesterday =
        jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24);
    mount_info_created(&server, 600, yesterday).await;

    match client
        .blob()
        .upload_large(
            "x",
            "x.bin",
            &data(),
            BlobUploadOptions::new(),
            BlobRetry::none(),
        )
        .await
    {
        Err(ApiError::Service {
            code: UploadLargeError::UploadNotFound,
        }) => {}
        other => panic!("expected UploadNotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_upload_large_retries_the_read_back() {
    let (client, server) = crate::mock_client().await;
    mount_started_and_parts(&server, 256, 1_000).await;
    mount_lost_completion(&server, 504).await;
    Mock::given(method("GET"))
        .and(path("/objects/info"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({
            "status": "error", "code": "RATE_LIMITED"
        })))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    mount_info(&server, 600).await;

    // One retry, which the read-back spends on the rate limit.
    let retry = BlobRetry::new().retries(1).delay(std::time::Duration::ZERO);
    let done = client
        .blob()
        .upload_large("x", "x.bin", &data(), BlobUploadOptions::new(), retry)
        .await
        .expect("the read-back should pass on the retry");
    assert_eq!(done.size, 600);
}

fn rules_reply() -> serde_json::Value {
    json!({
        "status": "success",
        "response": { "rules": [
            { "prefix": "invoices/", "private": true, "extensions": ["pdf"],
              "created_at": "2026-09-25T12:00:00.000Z" },
            { "prefix": "tmp/", "delete_after_days": 7,
              "created_at": "2026-09-25T12:00:00.000Z",
              "active_from": "2026-09-26T12:00:00.000Z" }
        ]}
    })
}

#[tokio::test]
async fn blob_rules_decodes_each_rule() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/account/settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(rules_reply()))
        .mount(&server)
        .await;

    let rules = client.blob().rules().await.expect("rules() should decode");
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].prefix, "invoices/");
    assert_eq!(rules[0].private, Some(true));
    assert_eq!(rules[0].extensions, ["pdf"]);
    assert_eq!(rules[0].active_from, None);
    assert_eq!(rules[1].delete_after_days, Some(7));
    assert!(rules[1].extensions.is_empty());
    assert!(rules[1].active_from.is_some());
}

#[tokio::test]
async fn blob_set_rules_sends_only_the_options_set() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PUT"))
        .and(path("/account/settings"))
        .and(body_json(json!({ "rules": [
            { "prefix": "invoices", "private": true, "extensions": ["pdf"] },
            { "prefix": "avatars", "max_size": 2097152, "expire": "30d",
              "cache_control": "max-age=86400" },
            { "prefix": "tmp", "delete_after_days": 7 }
        ]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(rules_reply()))
        .expect(1)
        .mount(&server)
        .await;

    let saved = client
        .blob()
        .set_rules(&[
            BlobRule::new("invoices").private(true).extensions(["pdf"]),
            BlobRule::new("avatars")
                .max_size(2_097_152)
                .expiry(BlobExpiry::Days(30))
                .cache_control("max-age=86400"),
            BlobRule::new("tmp").delete_after_days(7),
        ])
        .await
        .expect("set_rules() should return the saved rules");
    assert_eq!(saved.len(), 2);
}

#[tokio::test]
async fn blob_saved_rules_can_be_sent_back_unchanged() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/account/settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(rules_reply()))
        .mount(&server)
        .await;
    // Prefixes without the trailing `/`, and no empty extension list.
    Mock::given(method("PUT"))
        .and(path("/account/settings"))
        .and(body_json(json!({ "rules": [
            { "prefix": "invoices", "private": true, "extensions": ["pdf"] },
            { "prefix": "tmp", "delete_after_days": 7 }
        ]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(rules_reply()))
        .expect(1)
        .mount(&server)
        .await;

    let blob = client.blob();
    let current = blob.rules().await.expect("rules");
    let rules: Vec<BlobRule> = current.iter().map(BlobRule::from).collect();
    blob.set_rules(&rules).await.expect("set_rules");
}

#[tokio::test]
async fn blob_set_rules_maps_upgrade_required() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("PUT"))
        .and(path("/account/settings"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "status": "error", "code": "UPGRADE_REQUIRED"
        })))
        .mount(&server)
        .await;

    match client
        .blob()
        .set_rules(&[BlobRule::new("tmp").delete_after_days(1)])
        .await
    {
        Err(ApiError::Service {
            code: PutAccountSettingsError::UpgradeRequired,
        }) => {}
        other => panic!("expected UpgradeRequired, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_create_upload_token_sends_the_pinned_values() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/upload-tokens"))
        .and(body_json(json!({
            "name": "avatar", "prefix": "avatars/123", "private": false,
            "security_hash": false, "expire": null, "max_size": 2097152,
            "allowed_extensions": ["png", "webp"], "metadata": { "user": "123" },
            "expires_in": 300, "max_uses": 2
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "token": "squp_secret_value",
                          "expires_at": "2026-09-25T12:05:00.000Z",
                          "max_uses": 2 }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client
        .blob()
        .create_upload_token(
            BlobUploadToken::new()
                .name("avatar")
                .prefix("avatars/123")
                .private(false)
                .security_hash(false)
                .no_expiry()
                .max_size(2_097_152)
                .allowed_extensions(["png", "webp"])
                .metadata("user", "123")
                .expires_in(300)
                .max_uses(2),
        )
        .await
        .expect("create_upload_token() should decode the token");
    assert_eq!(created.token, "squp_secret_value");
    assert_eq!(created.max_uses, 2);
    let debug = format!("{created:?}");
    assert!(!debug.contains("squp_secret_value"), "{debug}");
    assert!(debug.contains("<redacted>"), "{debug}");
}

#[tokio::test]
async fn blob_upload_token_sends_an_expiry_or_nothing() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/upload-tokens"))
        .and(body_json(json!({ "expire": "6h" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "token": "squp_a", "expires_at": "2026-09-25T12:15:00.000Z",
                          "max_uses": 1 }
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/upload-tokens"))
        .and(body_json(json!({})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "token": "squp_b", "expires_at": "2026-09-25T12:15:00.000Z",
                          "max_uses": 1 }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let blob = client.blob();
    let pinned = BlobUploadToken::new().expiry(BlobExpiry::Hours(6));
    assert_eq!(
        blob.create_upload_token(pinned).await.expect("6h").token,
        "squp_a"
    );
    let bare = BlobUploadToken::new();
    assert_eq!(
        blob.create_upload_token(bare).await.expect("bare").token,
        "squp_b"
    );
}

#[tokio::test]
async fn blob_create_share_sends_the_limits() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/shares"))
        .and(body_json(json!({
            "object": "prv/1/reports/q3.pdf", "expires_in": 604800,
            "max_downloads": 5, "password": "hunter2hunter2"
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "status": "success",
            "response": {
                "id": "q8Zr2LwX7nT0vKc4Hs1YbA",
                "url": "https://files.squarecloud.dev/s/q8Zr2LwX7nT0vKc4Hs1YbA",
                "expires_at": "2026-10-02T12:00:00.000Z",
                "max_downloads": 5, "password": true,
                "object": "prv/1/reports/q3.pdf", "object_is_public": false
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let options = BlobShareOptions::new()
        .expires_in(604_800)
        .max_downloads(5)
        .password("hunter2hunter2");
    let debug = format!("{options:?}");
    assert!(!debug.contains("hunter2"), "{debug}");
    let share = client
        .blob()
        .create_share("prv/1/reports/q3.pdf", options)
        .await
        .expect("create_share() should decode the sample reply");
    assert_eq!(share.id, "q8Zr2LwX7nT0vKc4Hs1YbA");
    assert_eq!(share.max_downloads, Some(5));
    assert!(share.password);
    assert_eq!(share.object, "prv/1/reports/q3.pdf");
}

#[tokio::test]
async fn blob_create_share_with_defaults_sends_only_the_object() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("POST"))
        .and(path("/shares"))
        .and(body_json(json!({ "object": "pub/1/a.png" })))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "status": "error", "code": "TOO_MANY_SHARES"
        })))
        .expect(1)
        .mount(&server)
        .await;

    match client
        .blob()
        .create_share("pub/1/a.png", BlobShareOptions::new())
        .await
    {
        Err(ApiError::Service {
            code: PostSharesError::TooManyShares,
        }) => {}
        other => panic!("expected TooManyShares, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_shares_lists_and_revokes() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/shares"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": { "shares": [{
                "id": "q8Zr", "url": "https://files.squarecloud.dev/s/q8Zr",
                "object": "prv/1/reports/q3.pdf",
                "expires_at": "2026-10-02T12:00:00.000Z",
                "remaining_downloads": null, "password": false,
                "created_at": "2026-09-25T12:00:00.000Z"
            }]}
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/shares"))
        .and(body_json(json!({ "id": "q8Zr" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/shares"))
        .and(body_json(json!({ "id": "gone" })))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "status": "error", "code": "SHARE_NOT_FOUND"
        })))
        .mount(&server)
        .await;

    let blob = client.blob();
    let shares = blob.shares().await.expect("shares() should decode");
    assert_eq!(shares[0].object, "prv/1/reports/q3.pdf");
    assert_eq!(shares[0].remaining_downloads, None);
    assert!(blob.revoke_share("q8Zr").await.expect("revoke"));
    match blob.revoke_share("gone").await {
        Err(ApiError::Service {
            code: DeleteSharesError::ShareNotFound,
        }) => {}
        other => panic!("expected ShareNotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn blob_s3_credentials_hide_the_secret_in_debug() {
    let (client, server) = crate::mock_client().await;
    Mock::given(method("GET"))
        .and(path("/s3/credentials"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "success",
            "response": {
                "access_key_id": "SQ2_1_k7Hq2mX9",
                "secret_access_key": "vR8nLq2Wz5Tc1Yb7",
                "endpoint": "https://s3-blob.squarecloud.app",
                "region": "auto", "buckets": ["public", "private"],
                "access": { "read": true, "write": false },
                "expires_at": null
            }
        })))
        .mount(&server)
        .await;

    let creds = client
        .blob()
        .s3_credentials()
        .await
        .expect("s3_credentials() should decode");
    assert_eq!(creds.secret_access_key, "vR8nLq2Wz5Tc1Yb7");
    assert!(creds.access.read && !creds.access.write);
    assert_eq!(creds.expires_at, None);
    let debug = format!("{creds:?}");
    assert!(!debug.contains("vR8nLq2Wz5Tc1Yb7"), "{debug}");
    assert!(debug.contains("SQ2_1_k7Hq2mX9"), "{debug}");
}
