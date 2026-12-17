use serde_json::json;
use squarecloud::{
    ApiError, ServiceErrorCode,
    errors::BlobErrorCode,
    types::{
        BlobCopy, BlobDisposition, BlobDownloadOptions, BlobExpiry,
        BlobListOptions, BlobUpdate, BlobUploadOptions,
    },
};
use wiremock::matchers::{
    body_json, body_string_contains, method, path, query_param,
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
                code: BlobErrorCode::ObjectNotFound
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
            code: BlobErrorCode::InvalidObject,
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
            code: BlobErrorCode::ObjectAlreadyExists,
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
