use squarecloud::{Client, types::BlobRule};

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let blob = client.blob();
    // Saving replaces every rule, so keep the current ones and add one.
    let mut rules: Vec<BlobRule> = blob
        .rules()
        .await
        .unwrap()
        .iter()
        .map(BlobRule::from)
        .collect();
    rules.push(BlobRule::new("tmp").delete_after_days(7));
    for rule in blob.set_rules(&rules).await.unwrap() {
        println!("{rule:?}");
    }
}
