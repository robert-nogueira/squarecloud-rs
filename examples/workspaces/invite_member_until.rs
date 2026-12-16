use squarecloud::{
    Client,
    jiff::{SignedDuration, Timestamp},
    types::MemberGroup,
};

#[tokio::main]
async fn main() {
    let usage = "usage: cargo run --example invite_member_until -- <workspace_id> <invite_code>";
    let ws_id = std::env::args().nth(1).expect(usage);
    let code = std::env::args().nth(2).expect(usage);
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    // Read-only access for one week.
    let deadline = Timestamp::now()
        .checked_add(SignedDuration::from_hours(7 * 24))
        .unwrap();
    client
        .workspace(&ws_id)
        .invite_member_until(&code, MemberGroup::View, deadline)
        .await
        .unwrap();
}
