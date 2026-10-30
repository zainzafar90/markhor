#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, ProbePlan, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::usage_limits::LimitsReply;
use markhor_contract::usage_summary::UsageSummaryReply;
use serde_json::{Value, json};

use support::client::Client;
use support::flow::{send_new, wait_status};
use support::server::TestServer;
use support::usage_flow::{limits, limits_turn, window};

fn fakes() -> (Arc<FakeAdapter>, Arc<FakeAdapter>) {
    (
        FakeAdapter::new(Barriers::new()),
        FakeAdapter::new(Barriers::new()),
    )
}

async fn chat(client: &Client, harness: &str) -> ConversationId {
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "harness": harness });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);
    id
}

async fn run(client: &Client, id: ConversationId, text: &str) {
    let command = send_new(client, id, text).await;

    wait_status(client, id, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn limits_probe_once_per_five_minutes_and_unknown_stays_null() {
    let dir = tempfile::tempdir().unwrap();
    let (claude, codex) = fakes();
    let server = TestServer::start_harnesses(
        dir.path(),
        vec![(Harness::Claude, claude), (Harness::Codex, codex.clone())],
    );
    let client = server.client();
    let probed = limits(vec![window("codex:primary", 0.25)], Some("pro"));

    codex
        .probes
        .push_limits(ProbePlan::Answer(Ok(probed.clone())));
    codex.probes.push_limits(ProbePlan::Answer(Ok(probed)));

    let first: LimitsReply = client.get("/v1/usage/limits").await.json();
    let second: LimitsReply = client.get("/v1/usage/limits").await.json();

    assert_eq!(codex.probes.limits_asked(), 1);
    assert_eq!(first.agents[0].harness, Harness::Claude);
    assert_eq!(first.agents[0].latest, None);

    let latest = first.agents[1].latest.as_ref().unwrap();

    assert_eq!(latest.windows[0].used_fraction, Some(0.25));
    assert_eq!(latest.plan.as_deref(), Some("pro"));
    assert_eq!(second, first);
}

#[tokio::test]
async fn a_turn_s_limits_merge_into_its_agent_and_journal_once() {
    let dir = tempfile::tempdir().unwrap();
    let (claude, codex) = fakes();
    let server = TestServer::start_harnesses(
        dir.path(),
        vec![(Harness::Claude, claude), (Harness::Codex, codex.clone())],
    );
    let client = server.client();
    let id = chat(&client, "codex").await;
    let primary = |fraction| limits(vec![window("codex:primary", fraction)], None);

    codex.push_script(limits_turn(primary(0.5)));
    codex.push_script(limits_turn(primary(0.5)));
    run(&client, id, "first").await;
    run(&client, id, "same again").await;

    let reply: Value = client.get("/v1/usage/limits").await.value();
    let journaled = support::flow::journal(&client).await;
    let observed: Vec<_> = support::flow::of_type(&journaled, "usage.limits_observed");

    assert_eq!(reply["agents"][1]["latest"]["harness"], "codex");
    assert_eq!(
        reply["agents"][1]["latest"]["windows"][0]["used_fraction"],
        0.5
    );
    assert_eq!(reply["agents"][0]["latest"], Value::Null);
    assert_eq!(observed.len(), 1, "an unchanged reading is not journaled");
    assert_eq!(observed[0].conversation_id, None);
}

#[tokio::test]
async fn summary_sums_run_deltas_and_counts_unknown_runs() {
    let dir = tempfile::tempdir().unwrap();
    let (claude, codex) = fakes();
    let server = TestServer::start_harnesses(
        dir.path(),
        vec![
            (Harness::Claude, claude.clone()),
            (Harness::Codex, codex.clone()),
        ],
    );
    let client = server.client();
    let claude_chat = chat(&client, "claude").await;
    let codex_chat = chat(&client, "codex").await;

    claude.push_script(Script::new().session().usage(100, 10).completed());
    claude.push_script(Script::new().session().usage(40, 4).completed());
    codex.push_script(Script::new().session().text("no usage").completed());
    run(&client, claude_chat, "one").await;
    run(&client, claude_chat, "two").await;
    run(&client, codex_chat, "three").await;

    let week: UsageSummaryReply = client.get("/v1/usage/summary?range=week").await.json();
    let (claude_row, codex_row) = (&week.agents[0], &week.agents[1]);
    let claude_counts = claude_row.counts.unwrap();

    assert_eq!(
        (claude_row.harness, claude_row.runs, claude_row.unknown_runs),
        (Harness::Claude, 2, 0)
    );
    assert_eq!(
        (
            claude_counts.uncached_input_tokens,
            claude_counts.output_tokens
        ),
        (140, 14)
    );
    assert_eq!(claude_counts.cache_read_tokens, None);
    assert_eq!(
        (codex_row.runs, codex_row.unknown_runs, codex_row.counts),
        (1, 1, None)
    );
    assert_eq!(codex_row.models[0].unknown_runs, 1);

    for bad in ["/v1/usage/summary", "/v1/usage/summary?range=year"] {
        assert_eq!(client.get(bad).await.status, 400, "{bad}");
    }
}
