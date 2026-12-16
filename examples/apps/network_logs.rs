use jiff::{SignedDuration, Timestamp};
use squarecloud::Client;

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let app_id = std::env::args()
        .nth(1)
        .expect("usage: cargo run --example network_logs -- <app_id>");
    let end = Timestamp::now();
    let start = end - SignedDuration::from_hours(7 * 24);
    let logs = client.app(&app_id).network_logs(start, end).await.unwrap();
    println!("{logs:#?}");
}
