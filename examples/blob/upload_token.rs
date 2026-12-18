use squarecloud::{Client, types::BlobUploadToken};

#[tokio::main]
async fn main() {
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    // A token a browser can upload one avatar with, for 5 minutes.
    let created = client
        .blob()
        .create_upload_token(
            BlobUploadToken::new()
                .prefix("avatars")
                .allowed_extensions(["png", "jpg", "webp"])
                .max_size(2 * 1024 * 1024)
                .expires_in(300),
        )
        .await
        .unwrap();
    println!("token valid until {}", created.expires_at);
}
