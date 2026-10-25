use std::time::{Duration, Instant};

use serde_json::{Value, json};
use zenro_contract::ids::{CommandId, ConversationId, RunId};

use crate::support::client::{Client, HttpReply};
use crate::support::flow::{WAIT, journal, of_type};

pub fn steer_body(command_id: CommandId, run_id: RunId, text: &str) -> Value {
    json!({
        "command_id": command_id,
        "kind": "steer",
        "text": text,
        "settings": { "model": null },
        "expected_run_id": run_id,
    })
}

pub async fn steer(
    client: &Client,
    chat: ConversationId,
    command_id: CommandId,
    run_id: RunId,
    text: &str,
) -> HttpReply {
    let path = format!("/v1/conversations/{chat}/commands");

    client
        .post(&path, &steer_body(command_id, run_id, text))
        .await
}

/* the run of the chat's latest run.started */
pub async fn started_run(client: &Client, chat: ConversationId) -> RunId {
    let deadline = Instant::now() + WAIT;

    loop {
        let events = journal(client).await;
        let started = of_type(&events, "run.started")
            .into_iter()
            .rev()
            .find(|event| event.conversation_id == Some(chat))
            .and_then(|event| event.run_id);

        if let Some(run_id) = started {
            return run_id;
        }

        assert!(Instant::now() < deadline, "no run started");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
