use std::sync::Arc;

use markhor_adapter_fake::{FakeAdapter, ProbePlan, Script, Step};
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::command::CommandStatus;
use markhor_contract::context_window::COMPACT_COMMAND;
use markhor_contract::usage::{TokenCounts, Usage, UsageCompleteness, UsageScope};
use markhor_contract::usage_limits::{LimitWindow, ObservedLimits};
use serde_json::{Value, json};

use crate::support::client::Client;
use crate::support::flow::{create_conversation, send_new, wait_status};

pub fn window(id: &str, fraction: f64) -> LimitWindow {
    LimitWindow {
        id: id.to_owned(),
        label: id.to_owned(),
        used_fraction: Some(fraction),
        resets_at: Some("2026-10-25T12:00:00Z".to_owned()),
    }
}

pub fn limits(windows: Vec<LimitWindow>, plan: Option<&str>) -> ObservedLimits {
    ObservedLimits {
        windows,
        plan: plan.map(str::to_owned),
    }
}

/* a turn that reports limits mid-run */
pub fn limits_turn(seen: ObservedLimits) -> Script {
    Script::new()
        .session()
        .step(Step::Emit(AdapterEvent::LimitsObserved(seen)))
        .text("counted")
        .usage(7, 3)
        .context(5_000, Some(200_000))
        .completed()
}

pub async fn set_model(client: &Client, id: impl std::fmt::Display, model: &str) -> Value {
    let body = json!({ "default_model": model });
    let reply = client
        .post(&format!("/v1/conversations/{id}/settings"), &body)
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    reply.value()
}

/* a model change, run limits and probed limits */
pub async fn usage_flow(client: &Client, adapter: &Arc<FakeAdapter>) {
    let id = create_conversation(client).await;

    set_model(client, id, "fake-large").await;
    adapter.push_script(limits_turn(limits(vec![window("five_hour", 0.3)], None)));

    let command = send_new(client, id, "count my limits").await;

    wait_status(client, id, command, CommandStatus::Completed).await;

    let compact = send_new(client, id, COMPACT_COMMAND).await;

    wait_status(client, id, compact, CommandStatus::Completed).await;
    adapter.probes.push_limits(ProbePlan::Answer(Ok(limits(
        vec![window("weekly", 0.6)],
        Some("max"),
    ))));

    let reply = client.get("/v1/usage/limits").await;
    let latest = &reply.value()["agents"][0]["latest"];

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(latest["windows"].as_array().unwrap().len(), 2, "{latest}");
    assert_eq!(latest["plan"], "max");
}

/* a turn whose sub-agent tokens are missing */
pub fn partial_turn(uncached_input_tokens: u64, output_tokens: u64) -> Script {
    let run = TokenCounts {
        uncached_input_tokens,
        output_tokens,
        ..TokenCounts::default()
    };

    Script::new()
        .session()
        .step(Step::Emit(AdapterEvent::Usage(Usage {
            scope: UsageScope::SelfOnly,
            completeness: UsageCompleteness::ChildrenUnknown,
            run: Some(run),
            session: None,
            models: Vec::new(),
        })))
        .completed()
}
