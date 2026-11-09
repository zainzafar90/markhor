use std::time::{Duration, Instant};

use markhor_adapter_fake::FakeAdapter;
use markhor_contract::ids::{ConversationId, TransferId};
use serde_json::{Value, json};

use crate::support::client::Client;

pub fn peer(name: &str) -> Value {
    json!({ "kind": "peer", "peer_id": name })
}

pub fn local() -> Value {
    json!({ "kind": "local" })
}

pub async fn preview(client: &Client, chat: ConversationId, source: Value, target: Value) -> Value {
    let body = json!({ "conversation_id": chat, "source": source, "target": target });
    let reply = client.post("/v1/transfers/preview", &body).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

pub async fn start_move(
    client: &Client,
    chat: ConversationId,
    source: Value,
    target: Value,
) -> (TransferId, Value) {
    let transfer = TransferId::new_v7();
    let body = json!({
        "transfer_id": transfer, "conversation_id": chat, "source": source, "target": target
    });
    let reply = client.post("/v1/transfers", &body).await;

    assert!(reply.status == 200 || reply.status == 202, "{}", reply.body);

    (transfer, reply.value())
}

/* target machine's account id */
pub async fn preview_account(
    client: &Client,
    chat: ConversationId,
    target: Value,
    account: &str,
) -> Value {
    let body = json!({
        "conversation_id": chat, "source": local(), "target": target, "target_account": account
    });
    let reply = client.post("/v1/transfers/preview", &body).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

pub async fn start_move_account(
    client: &Client,
    chat: ConversationId,
    target: Value,
    account: &str,
) -> TransferId {
    let transfer = TransferId::new_v7();
    let body = json!({
        "transfer_id": transfer, "conversation_id": chat, "source": local(), "target": target,
        "target_account": account
    });
    let reply = client.post("/v1/transfers", &body).await;

    assert!(reply.status == 200 || reply.status == 202, "{}", reply.body);

    transfer
}

pub async fn wait_move(client: &Client, transfer: TransferId, states: &[&str]) -> Value {
    let started = Instant::now();

    loop {
        let reply = client.get(&format!("/v1/transfers/{transfer}")).await;
        let view = reply.value();

        if states.iter().any(|state| view["state"] == *state) {
            return view;
        }

        assert!(
            started.elapsed() < Duration::from_secs(60),
            "move stayed {} ({})",
            view["state"],
            view["reason"]
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

pub async fn chats(client: &Client, archived: bool) -> Vec<Value> {
    let reply = client
        .get(&format!("/v1/conversations?archived={archived}"))
        .await;

    reply.value()["conversations"].as_array().unwrap().clone()
}

pub async fn chat_of(client: &Client, chat: ConversationId) -> Option<Value> {
    for archived in [false, true] {
        let found = chats(client, archived)
            .await
            .into_iter()
            .find(|each| each["conversation_id"] == json!(chat));

        if found.is_some() {
            return found;
        }
    }

    None
}

pub async fn wait_starts(adapter: &FakeAdapter, count: usize) -> bool {
    let started = Instant::now();

    while started.elapsed() < Duration::from_secs(15) {
        if adapter.starts().len() >= count {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}
