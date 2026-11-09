#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::accounts::{added, chat_on, say, start};
use support::flow::create_conversation;
use support::hub::pair_peer;
use support::transfer_moves::{
    chat_of, local, peer, preview, preview_account, start_move, start_move_account, wait_move,
};
use support::transfer_world::move_world;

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

    /* mac's Default is signed out, whatever work account */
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

fn signed_in(account: &serde_json::Value) -> String {
    let folder = account["folder"].as_str().unwrap().to_owned();

    std::fs::write(format!("{folder}/signed-in"), "").unwrap();

    folder
}

#[tokio::test]
async fn a_move_names_the_targets_account_and_the_chat_runs_on_it() {
    let root = tempfile::tempdir().unwrap();
    let hub = start(&root.path().join("hub"));
    let mac = start(&root.path().join("mac"));
    let client = hub.server.client();
    let mac_client = mac.server.client();

    pair_peer(root.path(), &hub.server, "mac", &mac.server);

    let account = added(&mac_client, "claude", "Mac work").await;
    let id = account["account_id"].as_str().unwrap().to_owned();
    let folder = signed_in(&account);
    let chat = create_conversation(&client).await;

    say(&client, chat, "from the hub").await;

    let shown = preview_account(&client, chat, peer("mac"), &id).await;

    assert_eq!(shown["refusals"], serde_json::json!([]), "{shown}");
    assert_eq!(shown["target_accounts"][0]["account_id"], id.as_str());

    let transfer = start_move_account(&client, chat, peer("mac"), &id).await;
    let done = wait_move(&client, transfer, &["committed", "failed"]).await;

    assert_eq!(done["state"], "committed", "{done}");
    assert_eq!(done["target_account"], id.as_str());

    let moved = serde_json::from_value(done["target_conversation_id"].clone()).unwrap();

    assert_eq!(
        chat_of(&mac_client, moved).await.unwrap()["account_id"],
        id.as_str()
    );

    say(&mac_client, moved, "on the mac account").await;

    assert_eq!(
        mac.claude.starts().last().unwrap().spawn.config_dir,
        Some(std::path::PathBuf::from(folder))
    );
}

#[tokio::test]
async fn an_account_the_target_does_not_have_stops_the_move() {
    let root = tempfile::tempdir().unwrap();
    let hub = start(&root.path().join("hub"));
    let mac = start(&root.path().join("mac"));
    let client = hub.server.client();
    let elsewhere = added(&client, "claude", "Hub only").await;
    let id = elsewhere["account_id"].as_str().unwrap().to_owned();
    let chat = create_conversation(&client).await;

    pair_peer(root.path(), &hub.server, "mac", &mac.server);
    say(&client, chat, "from the hub").await;

    let shown = preview_account(&client, chat, peer("mac"), &id).await;

    assert_eq!(shown["refusals"][0]["reason"], "account_missing", "{shown}");

    let transfer = start_move_account(&client, chat, peer("mac"), &id).await;
    let done = wait_move(&client, transfer, &["committed", "failed"]).await;

    assert_eq!(done["state"], "failed", "{done}");
}

#[tokio::test]
async fn a_request_without_an_account_still_lands_on_the_default_account() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let chat = create_conversation(&hub).await;

    say(&hub, chat, "from the hub").await;

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed"]).await;

    assert_eq!(done["state"], "committed", "{done}");
    assert!(done.get("target_account").is_none(), "{done}");

    let moved = serde_json::from_value(done["target_conversation_id"].clone()).unwrap();

    assert!(chat_of(&mac, moved).await.unwrap()["account_id"].is_null());
}
