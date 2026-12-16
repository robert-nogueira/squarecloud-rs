use squarecloud::Client;

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let ws_id = args.next().expect(
        "usage: cargo run --example add_apps -- <workspace_id> <app_id>...",
    );
    let app_ids: Vec<String> = args.collect();
    let app_ids: Vec<&str> = app_ids.iter().map(String::as_str).collect();
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    client.workspace(&ws_id).add_apps(&app_ids).await.unwrap();
}
