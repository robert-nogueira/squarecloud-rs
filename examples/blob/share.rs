use squarecloud::{Client, types::BlobShareOptions};

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let object = std::env::args()
        .nth(1)
        .expect("usage: cargo run --example blob_share -- <object_id>");
    let blob = client.blob();
    // A link valid for a week and 5 downloads.
    let options = BlobShareOptions::new()
        .expires_in(7 * 24 * 60 * 60)
        .max_downloads(5);
    let share = blob.create_share(&object, options).await.unwrap();
    println!("{} until {}", share.url, share.expires_at);
    for active in blob.shares().await.unwrap() {
        println!("{} -> {}", active.id, active.object);
    }
    blob.revoke_share(&share.id).await.unwrap();
}
