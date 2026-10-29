#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/mod.rs"]
mod kit;

use std::sync::Arc;

use kit::{pair, start, until};
use serde_json::json;
use zenro_mobile::{ChatHandle, ZenroClient};

async fn open(client: &ZenroClient, id: &str) -> Arc<ChatHandle> {
    until("the chat in the list", || {
        client.open_chat(id.to_owned()).ok().map(|_| ())
    })
    .await;

    client.open_chat(id.to_owned()).unwrap()
}

fn command(text: &str) -> serde_json::Value {
    json!({ "command_id": zenro_contract::ids::CommandId::new_v7().to_string(), "kind": "queue_next",
            "text": text, "settings": { "model": null } })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_long_chat_pages_older_blocks_without_duplicates() {
    let dir = tempfile::tempdir().unwrap();
    let (_server, owner) = start(dir.path()).await;
    let _first = owner.chat("a").await;
    let _second = owner.chat("b").await;
    let bulk = owner.chat("m0").await;

    for n in 1..45 {
        owner
            .post(
                &format!("/v1/conversations/{bulk}/commands"),
                command(&format!("m{n}")),
            )
            .await;
    }

    until("every turn to finish", || {
        let page = futures_blocking(&owner, &bulk);

        (page >= 100).then_some(())
    })
    .await;

    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;
    let chat = open(&client, &bulk).await;

    until("the tail page", || {
        (chat.row_keys().len() > 20).then_some(())
    })
    .await;
    assert!(chat.has_older());

    let before = chat.row_keys().len();
    let seen = chat.rows_since(0).revision;

    chat.load_older().await.unwrap();

    let keys = chat.row_keys();
    let unique: std::collections::HashSet<_> = keys.iter().collect();

    assert!(keys.len() > before);
    assert_eq!(unique.len(), keys.len());
    let delta = chat.rows_since(seen);

    /* new turns may still be arriving, so judge the delta against its own total */
    assert!(
        delta.reset
            || delta
                .inserted
                .iter()
                .all(|insert| insert.index < delta.total)
    );
}

fn futures_blocking(owner: &kit::Owner, chat: &str) -> usize {
    let owner_http = owner.http.clone();
    let (base, token, path) = (
        owner.base.clone(),
        owner.token.clone(),
        format!("/v1/conversations/{chat}/blocks?limit=100"),
    );

    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();

                rt.block_on(async move {
                    let reply = owner_http
                        .get(format!("{base}{path}"))
                        .bearer_auth(token)
                        .send()
                        .await
                        .unwrap();
                    let value: serde_json::Value =
                        serde_json::from_str(&reply.text().await.unwrap()).unwrap();

                    if value["next_before"].is_null() {
                        0
                    } else {
                        100
                    }
                })
            })
            .join()
            .unwrap()
    })
}
