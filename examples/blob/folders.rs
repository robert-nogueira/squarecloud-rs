use squarecloud::{Client, types::BlobListOptions};

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    let prefix = std::env::args().nth(1).unwrap_or_default();
    // A directory listing: files right under `prefix`, and its subfolders.
    let mut options = BlobListOptions::new().prefix(prefix).folders();
    loop {
        let page = client.blob().list_with(options.clone()).await.unwrap();
        for folder in &page.folders {
            println!("{folder}");
        }
        for object in &page.objects {
            println!("{} ({} bytes)", object.id, object.size);
        }
        match page.continuation_token {
            Some(token) => options = options.cursor(token),
            None => break,
        }
    }
}
