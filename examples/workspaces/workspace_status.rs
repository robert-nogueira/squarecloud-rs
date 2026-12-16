use squarecloud::Client;

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let ws_id = std::env::args().nth(1).expect(
        "usage: cargo run --example workspace_status -- <workspace_id>",
    );
    let workspace = client.workspace(&ws_id);
    println!("apps: {:#?}", workspace.apps_status().await.unwrap());
    println!(
        "databases: {:#?}",
        workspace.databases_status().await.unwrap()
    );
}
