use squarecloud::{Client, types::BlobDownloadOptions};

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let object = std::env::args()
        .nth(1)
        .expect("usage: cargo run --example blob_download_url -- <object_id>");
    // A ten-minute link, for a private object.
    let link = client
        .blob()
        .download_url(&object, BlobDownloadOptions::new().expires_in(600))
        .await
        .unwrap();
    println!("{} (expires {:?})", link.url, link.expires_at);
}
