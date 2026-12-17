use squarecloud::Client;

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let object = std::env::args()
        .nth(1)
        .expect("usage: cargo run --example blob_info -- <object_id>");
    let info = client.blob().info(&object).await.unwrap();
    println!("{info:#?}");
}
