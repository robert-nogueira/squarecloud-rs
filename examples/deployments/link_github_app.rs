use squarecloud::Client;

#[tokio::main]
async fn main() {
    let usage = "usage: cargo run --example link_github_app -- <app_id> <owner/repo> <branch>";
    let app_id = std::env::args().nth(1).expect(usage);
    let repository = std::env::args().nth(2).expect(usage);
    let branch = std::env::args().nth(3).expect(usage);
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let linked = client
        .app(&app_id)
        .link_github_app(&repository, &branch)
        .await
        .unwrap();
    println!("linked {} ({})", linked.full_name, linked.branch);
}
