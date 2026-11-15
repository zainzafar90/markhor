#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use kit::{pair, start, until};
use markhor_mobile::{IdleMode, ShelfRule};
use serde_json::json;

fn marks_of(list: &serde_json::Value, id: &str) -> serde_json::Value {
    list["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|chat| chat["conversation_id"] == id)
        .map(|chat| chat["marks"].clone())
        .unwrap_or_default()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_phone_reads_and_writes_the_servers_shelf_and_compaction_settings() {
    let dir = tempfile::tempdir().unwrap();
    let (_server, owner) = start(dir.path()).await;
    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;
    let fresh = client.shelf_setting(None).await.unwrap();

    assert!(!fresh.configured);
    assert_eq!(fresh.rule, ShelfRule::default());

    let rule = ShelfRule {
        after_days: None,
        keep_open_prs: false,
    };
    let saved = client.set_shelf_setting(rule.clone(), None).await.unwrap();

    assert!(saved.configured);
    assert_eq!(client.shelf_setting(None).await.unwrap().rule, rule);

    let web_view = owner.get("/v1/settings/shelf").await;

    assert_eq!(web_view["after"], json!("never"));
    assert_eq!(web_view["keep_open_prs"], json!(false));

    assert_eq!(client.idle_mode(None).await.unwrap(), IdleMode::OnReturn);
    client.set_idle_mode(IdleMode::Never, None).await.unwrap();
    assert_eq!(
        owner.get("/v1/settings/idle-compaction").await["mode"],
        json!("never")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_keep_on_deck_mark_from_the_phone_reaches_the_server_and_migrates_once() {
    let dir = tempfile::tempdir().unwrap();
    let (_server, owner) = start(dir.path()).await;
    let id = owner.chat("say hello").await;
    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;

    client.refresh().await.unwrap();
    until("the chat in the phone's list", || {
        client
            .inbox_snapshot()
            .cards
            .iter()
            .any(|card| card.id == id)
            .then_some(())
    })
    .await;

    let handled = client
        .migrate_kept_chats(vec![id.clone(), "from-another-server".into()], None)
        .await
        .unwrap();

    assert_eq!(handled, vec![id.clone()]);

    let list = owner.get("/v1/conversations").await;

    assert_eq!(marks_of(&list, &id)["keep_on_deck"], json!(true));

    client
        .set_keep_on_deck(id.clone(), false, None)
        .await
        .unwrap();

    assert!(marks_of(&owner.get("/v1/conversations").await, &id)["keep_on_deck"].is_null());
}
