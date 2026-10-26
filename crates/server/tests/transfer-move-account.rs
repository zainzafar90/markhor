#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::accounts::{added, chat_on, say, start};
use support::transfer_moves::{chat_of, local, peer, preview, start_move, wait_move};
use support::transfer_world::pair_peer;

#[tokio::test]
async fn a_chat_on_a_work_account_is_judged_against_the_targets_default_account() {
    let root = tempfile::tempdir().unwrap();
    let hub = start(&root.path().join("hub"));
    let mac = start(&root.path().join("mac"));
    let client = hub.server.client();

    pair_peer(root.path(), &hub.server, "mac", &mac.server);

    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap().to_owned();
    let chat = chat_on(&client, "claude", &id).await;

    say(&client, chat, "from the work account").await;

    assert!(chat_of(&client, chat).await.unwrap()["account_id"].is_string());

    /* the mac's Default account is signed out here, whatever the work account is */
    let shown = preview(&client, chat, local(), peer("mac")).await;

    assert_eq!(
        shown["refusals"][0]["reason"], "agent_signed_out",
        "{shown}"
    );

    let (transfer, _) = start_move(&client, chat, local(), peer("mac")).await;
    let done = wait_move(&client, transfer, &["committed", "failed"]).await;

    assert_eq!(done["state"], "failed", "{done}");
    assert!(chat_of(&client, chat).await.unwrap()["chat_move"].is_null());
}
