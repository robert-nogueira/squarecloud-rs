use squarecloud::{Client, types::BlobUpdate};

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let object = std::env::args()
        .nth(1)
        .expect("usage: cargo run --example blob_make_private -- <object_id>");
    let results = client
        .blob()
        .update(&[object.as_str()], BlobUpdate::new().private(true))
        .await
        .unwrap();
    // Changing the visibility changes the id: keep the new one.
    for result in results {
        match (result.ok, result.id) {
            (true, Some(id)) => println!("{} is now {id}", result.object),
            _ => println!("{} failed: {:?}", result.object, result.code),
        }
    }
}
