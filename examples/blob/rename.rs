use squarecloud::{Client, types::BlobCopy};

#[tokio::main]
async fn main() {
    let usage = "usage: cargo run --example blob_rename -- <object_id> <new_name> [prefix]";
    let object = std::env::args().nth(1).expect(usage);
    let name = std::env::args().nth(2).expect(usage);
    let mut to = BlobCopy::to(name).move_source();
    if let Some(prefix) = std::env::args().nth(3) {
        to = to.prefix(prefix);
    }
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let renamed = client.blob().copy(&object, to).await.unwrap();
    println!("{} -> {}", renamed.source, renamed.id);
}
