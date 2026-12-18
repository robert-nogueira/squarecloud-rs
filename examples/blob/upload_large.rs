use squarecloud::{
    Client,
    types::{BlobRetry, BlobUploadOptions},
};

#[tokio::main]
async fn main() {
    let usage =
        "usage: cargo run --example blob_upload_large -- <file> <name>";
    let file = std::env::args().nth(1).expect(usage);
    let name = std::env::args().nth(2).expect(usage);
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    // Up to 10 GiB, sent in parts. A part that fails for a passing reason
    // is retried; one that keeps failing aborts the upload.
    let bytes = std::fs::read(&file).unwrap();
    let object = client
        .blob()
        .upload_large(
            &name,
            &file,
            &bytes,
            BlobUploadOptions::new().private(true),
            BlobRetry::new(),
        )
        .await
        .unwrap();
    println!(
        "{} ({} bytes in {} parts)",
        object.id, object.size, object.parts
    );
}
