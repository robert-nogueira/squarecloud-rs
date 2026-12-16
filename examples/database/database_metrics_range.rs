use squarecloud::{Client, types::MetricsRange};

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let database_id = std::env::args().nth(1).expect(
        "usage: cargo run --example database_metrics_range -- <database_id>",
    );
    let points = client
        .database(&database_id)
        .metrics_range(MetricsRange::Week)
        .await
        .unwrap();
    println!("{points:#?}");
}
