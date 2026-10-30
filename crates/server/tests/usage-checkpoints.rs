#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::usage::{TokenCounts, Usage, UsageCompleteness, UsageScope};

use support::binary::markhor_cli;
use support::flow::{create_conversation, journal, send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

fn counts(input: u64) -> TokenCounts {
    TokenCounts {
        uncached_input_tokens: input,
        output_tokens: input / 10,
        ..TokenCounts::default()
    }
}

/* the agent states only its running total */
fn turn_with_total(input: u64) -> Script {
    Script::new()
        .session()
        .text("ok")
        .step(Step::Emit(AdapterEvent::Usage(Usage {
            scope: UsageScope::Tree,
            completeness: UsageCompleteness::Complete,
            run: None,
            session: Some(counts(input)),
            models: Vec::new(),
        })))
        .completed()
}

#[tokio::test]
async fn running_totals_become_per_run_usage_across_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    for input in [100, 140, 90] {
        adapter.push_script(turn_with_total(input));
    }

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let id = create_conversation(&client).await;

    for text in ["first", "resumed", "after a reset"] {
        let command = send_new(&client, id, text).await;

        wait_status(&client, id, command, CommandStatus::Completed).await;
    }

    let runs: Vec<Option<TokenCounts>> = journal(&client)
        .await
        .iter()
        .filter_map(|event| match &event.event {
            Event::RunUsage(usage) => Some(usage.run),
            _ => None,
        })
        .collect();

    assert_eq!(runs, [Some(counts(100)), Some(counts(40)), None]);
    server.stop();

    let before = checkpoints(dir.path());
    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];

    assert!(markhor_cli(&args).await.status.success());
    assert_eq!(checkpoints(dir.path()), before);
    assert!(
        before[0].contains("\"uncached_input_tokens\":90"),
        "{before:?}"
    );
}

fn checkpoints(dir: &Path) -> Vec<String> {
    let conn = database(dir);
    let mut statement = conn.prepare("SELECT usage FROM usage_checkpoints").unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}
