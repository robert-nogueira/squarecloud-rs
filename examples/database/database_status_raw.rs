use squarecloud::Client;

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let database_id = std::env::args().nth(1).expect(
        "usage: cargo run --example database_status_raw -- <database_id>",
    );
    let stats = client.database(&database_id).status_raw().await.unwrap();
    println!("{stats:#?}");
}
