use squarecloud::Client;

#[tokio::main]
async fn main() {
    let ws_id = std::env::args().nth(1).expect(
        "usage: cargo run --example change_member_permissions -- <workspace_id> <member_id> <role>",
    );
    let member_id = std::env::args().nth(2).expect(
        "usage: cargo run --example change_member_permissions -- <workspace_id> <member_id> <role>",
    );
    let role = std::env::args().nth(3).expect(
        "usage: cargo run --example change_member_permissions -- <workspace_id> <member_id> <role>",
    );
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    client
        .workspace(&ws_id)
        .change_member_permissions(&member_id, &role)
        .await
        .unwrap();
}
