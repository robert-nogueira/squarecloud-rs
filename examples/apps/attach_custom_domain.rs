use squarecloud::{Client, types::CustomDomainAttach};

#[tokio::main]
async fn main() {
    let usage =
        "usage: cargo run --example attach_custom_domain -- <app_id> <domain>";
    let app_id = std::env::args().nth(1).expect(usage);
    let domain = std::env::args().nth(2).expect(usage);
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    match client
        .app(&app_id)
        .attach_custom_domain(&domain)
        .await
        .unwrap()
    {
        CustomDomainAttach::Attached => println!("{domain} attached"),
        CustomDomainAttach::VerificationRequired(record) => println!(
            "create a {} record named {} with the value {}, then run again",
            record.record_type, record.name, record.value
        ),
        _ => {}
    }
}
