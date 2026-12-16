use squarecloud::Client;

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let ws_id = args.next().expect(
        "usage: cargo run --example share_databases -- <workspace_id> <database_id>...",
    );
    let ids: Vec<String> = args.collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    client.workspace(&ws_id).add_databases(&ids).await.unwrap();
}
