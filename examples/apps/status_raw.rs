use squarecloud::Client;

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let app_id = std::env::args()
        .nth(1)
        .expect("usage: cargo run --example app_status_raw -- <app_id>");
    let stats = client.app(&app_id).status_raw().await.unwrap();
    println!(
        "cpu {}% ram {} MB storage {} bytes",
        stats.cpu, stats.ram, stats.storage
    );
}
