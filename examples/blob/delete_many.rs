use squarecloud::Client;

#[tokio::main]
async fn main() {
    let ids: Vec<String> = std::env::args().skip(1).collect();
    assert!(
        !ids.is_empty(),
        "usage: cargo run --example blob_delete_many -- <object_id>..."
    );
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let result = client.blob().delete_many(&ids).await.unwrap();
    println!("deleted: {:?}", result.deleted);
    println!("not found: {:?}", result.not_found);
    for failure in &result.failed {
        println!("failed: {} ({:?}), retry it", failure.id, failure.code);
    }
}
