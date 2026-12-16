use squarecloud::{
    Client,
    jiff::{SignedDuration, Timestamp},
    types::{MemberGroup, MemberUpdate},
};

#[tokio::main]
async fn main() {
    let usage = "usage: cargo run --example update_member -- <workspace_id> <member_id>";
    let ws_id = std::env::args().nth(1).expect(usage);
    let member_id = std::env::args().nth(2).expect(usage);
    let client =
        Client::new(std::env::var("API_TOKEN").expect("set API_TOKEN"));
    // Maintain access for 30 days, without the workspace alerts.
    let deadline = Timestamp::now()
        .checked_add(SignedDuration::from_hours(30 * 24))
        .unwrap();
    let update = MemberUpdate::new()
        .group(MemberGroup::Maintain)
        .alerts(false)
        .expires_at(deadline);
    client
        .workspace(&ws_id)
        .update_member(&member_id, update)
        .await
        .unwrap();
}
