use squarecloud::Client;

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let creds = client.blob().s3_credentials().await.unwrap();
    // Debug output hides the secret access key.
    println!("{creds:#?}");
}
