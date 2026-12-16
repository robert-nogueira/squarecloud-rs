use squarecloud::Client;

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let app_id = std::env::args()
        .nth(1)
        .expect("usage: cargo run --example network_outbound -- <app_id>");
    let outbound = client.app(&app_id).network_outbound().await.unwrap();
    for host in &outbound.hosts {
        println!("{} ({} connections)", host.host, host.connections);
    }
    println!("other hosts: {}", outbound.other.hosts);
}
