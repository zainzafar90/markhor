use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use markhor_contract::run_end::EndReason;
use serde_json::{Value, json};

use crate::support::client::{Client, HttpReply};
use crate::support::flow::{create_conversation, send_new, wait_status};
use crate::support::recovery::database;
use crate::support::schedule::now_unix;
use crate::support::server::TestServer;

pub const HOUR: i64 = 3600;

pub fn limit_script() -> Script {
    Script::new()
        .session()
        .step(Step::Emit(AdapterEvent::EndReason(EndReason::UsageLimit)))
        .end(TurnEndStatus::Failed, Some("Usage limit reached"))
}

pub fn full_window(dir: &std::path::Path, resets_at: i64) {
    let stamp = jiff::Timestamp::from_second(resets_at).unwrap().to_string();
    let limits = json!({
        "harness": "fake",
        "windows": [{ "id": "5h", "label": "5 hour", "used_fraction": 1.0, "resets_at": stamp }],
        "plan": null,
        "observed_at": "2026-10-26T08:00:00Z",
    });

    database(dir)
        .execute(
            "INSERT OR REPLACE INTO agent_limits (harness, account_id, limits) VALUES ('fake', '', ?1)",
            [limits.to_string()],
        )
        .unwrap();
}

pub async fn offer(client: &Client, chat: ConversationId) -> Value {
    let reply = client
        .get(&format!("/v1/conversations/{chat}/schedule/resume"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()["offer"].clone()
}

pub async fn resume(
    client: &Client,
    chat: ConversationId,
    task_id: &str,
    run_id: &Value,
) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/schedule/resume"),
            &json!({ "task_id": task_id, "run_id": run_id }),
        )
        .await
}

pub async fn limited_chat(
    dir: &std::path::Path,
    barriers: &Arc<Barriers>,
) -> (TestServer, ConversationId) {
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(limit_script());

    let server = TestServer::start(dir, adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "big job").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;
    server.stop();
    full_window(dir, now_unix(barriers) + HOUR);

    (
        TestServer::start(dir, FakeAdapter::new(barriers.clone())),
        chat,
    )
}
