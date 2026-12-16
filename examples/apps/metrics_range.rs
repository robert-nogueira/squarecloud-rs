use squarecloud::{Client, types::MetricsRange};

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let app_id = std::env::args()
        .nth(1)
        .expect("usage: cargo run --example app_metrics_range -- <app_id>");
    let points = client
        .app(&app_id)
        .metrics_range(MetricsRange::Week)
        .await
        .unwrap();
    for point in points {
        println!(
            "{} cpu {:.1}% (peak {:?}) ram {:.0} MB (peak {:?})",
            point.date, point.cpu, point.cpu_max, point.ram, point.ram_max
        );
    }
}
