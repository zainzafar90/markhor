use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use markhor_contract::run_end::EndReason;
use markhor_contract::usage_limits::{LimitWindow, ObservedLimits};
use serde_json::{Value, json};

use crate::support::client::Client;
use crate::support::flow::{create_conversation, mark, send_new, wait_status};
use crate::support::schedule::now_unix;
use crate::support::schedule_resume::{HOUR, offer};
use crate::support::server::TestServer;

pub const CONTINUE: &str = "Continue where you left off.";

pub fn limit_until(resets_at: i64) -> Script {
    limit_after(Script::new().session(), resets_at)
}

/* reports a full window, then ends on the limit */
pub fn limit_after(before: Script, resets_at: i64) -> Script {
    let window = LimitWindow {
        id: "5h".to_owned(),
        label: "5 hour".to_owned(),
        used_fraction: Some(1.0),
        resets_at: Some(jiff::Timestamp::from_second(resets_at).unwrap().to_string()),
    };
    let limits = ObservedLimits {
        windows: vec![window],
        plan: None,
    };

    before
        .step(Step::Emit(AdapterEvent::LimitsObserved(limits)))
        .step(Step::Emit(AdapterEvent::EndReason(EndReason::UsageLimit)))
        .end(TurnEndStatus::Failed, Some("Usage limit reached"))
}

pub async fn set_auto_resume(client: &Client, chat: ConversationId, on: bool) -> Value {
    let reply = mark(
        client,
        chat,
        json!({ "mark": "auto_resume", "auto_resume": on }),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

pub async fn armed(client: &Client, chat: ConversationId) -> Option<String> {
    offer(client, chat).await["armed"]["task_id"]
        .as_str()
        .map(str::to_owned)
}

pub async fn task_count(client: &Client) -> usize {
    let list = client.get("/v1/schedule/tasks").await;

    assert_eq!(list.status, 200, "{}", list.body);

    list.value()["tasks"].as_array().map_or(0, Vec::len)
}

/* opted in, then one turn ends on the limit */
pub async fn limited_auto_chat(
    dir: &std::path::Path,
    barriers: &Arc<Barriers>,
) -> (TestServer, Arc<FakeAdapter>, ConversationId) {
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(limit_until(now_unix(barriers) + HOUR));

    let server = TestServer::start(dir, adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    set_auto_resume(&client, chat, true).await;

    let command = send_new(&client, chat, "big job").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;

    (server, adapter, chat)
}
