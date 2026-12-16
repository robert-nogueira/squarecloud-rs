use squarecloud::{Client, types::WorkspaceUpdate};

#[tokio::main]
async fn main() {
    let usage =
        "usage: cargo run --example update_workspace -- <workspace_id> <name>";
    let ws_id = std::env::args().nth(1).expect(usage);
    let name = std::env::args().nth(2).expect(usage);
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let updated = client
        .workspace(&ws_id)
        .update(WorkspaceUpdate::new().name(name).icon("rocket", "blue"))
        .await
        .unwrap();
    println!("{updated:#?}");
}
