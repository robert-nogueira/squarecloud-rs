use squarecloud::Client;

#[tokio::main]
async fn main() {
    let app_id = std::env::args()
        .nth(1)
        .expect("usage: cargo run --example unlink_github_app -- <app_id>");
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    client.app(&app_id).unlink_github_app().await.unwrap();
}
