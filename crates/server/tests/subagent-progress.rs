#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::adapter::AdapterNote;
use markhor_contract::block::{BlockKind, BlockPage};
use markhor_contract::command::CommandStatus;
use markhor_contract::subagent_facts::{STEPS_LIMIT, SubagentFacts};
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};
use support::flow::{create_conversation, page, send_new, wait_status};
use support::server::TestServer;

const CALL: &str = "toolu_018KtoDGi7PryvcFdRWgFPzm";

fn update(tool: &str, uses: u32, status: SubagentStatus) -> SubagentUpdate {
    SubagentUpdate {
        tool_id: CALL.into(),
        task_id: "a412f30077dfd84dd".into(),
        status,
        description: "Child".into(),
        summary: (status == SubagentStatus::Completed).then(|| "CHILD_DONE".to_owned()),
        last_tool: Some(tool.into()),
        tool_uses: uses,
        total_tokens: 22278,
    }
}

fn subagent_of(page: &BlockPage) -> SubagentFacts {
    page.blocks
        .iter()
        .find_map(|block| match &block.kind {
            BlockKind::Tool { facts, .. } => facts.subagent.as_deref().cloned(),
            _ => None,
        })
        .unwrap()
}

async fn run(script: Script) -> BlockPage {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(script.completed());

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "go").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    page(&client, chat).await
}

fn agent_call() -> Script {
    Script::new()
        .session()
        .tool_call(CALL, "Agent", r#"{"description":"Child","prompt":"p"}"#)
}

#[tokio::test]
async fn progress_lands_on_the_agent_call_and_the_end_keeps_its_summary() {
    let script = agent_call()
        .subagent(update("Read", 1, SubagentStatus::Running))
        .subagent(update("Grep", 2, SubagentStatus::Running))
        .subagent(update("Grep", 2, SubagentStatus::Completed))
        .tool_result(CALL, false, "done");
    let facts = subagent_of(&run(script).await);

    assert_eq!(facts.status, SubagentStatus::Completed);
    assert_eq!(facts.steps, ["Read", "Grep"]);
    assert_eq!(facts.summary.as_deref(), Some("CHILD_DONE"));
    assert_eq!((facts.tool_uses, facts.total_tokens), (2, 22278));
}

#[tokio::test]
async fn a_long_run_keeps_the_newest_fifty_steps() {
    let script = (0..70).fold(agent_call(), |script, index| {
        script.subagent(update(
            &format!("Tool{index}"),
            index,
            SubagentStatus::Running,
        ))
    });
    let last = update("Last", 70, SubagentStatus::Stopped);
    let facts = subagent_of(&run(script.subagent(last)).await);

    assert_eq!(facts.steps.len(), STEPS_LIMIT);
    assert_eq!(facts.steps.last().map(String::as_str), Some("Last"));
    assert_eq!(facts.steps[0], "Tool21");
}

#[tokio::test]
async fn a_child_ending_while_parked_reads_ended_after_reload() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let launched = agent_call()
        .subagent(update("Read", 1, SubagentStatus::Running))
        .tool_result(CALL, false, "launched");

    adapter.push_script(launched.completed());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "go").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(
        subagent_of(&page(&client, chat).await).status,
        SubagentStatus::Running
    );

    let note = AdapterNote::ParkedSubagent {
        conversation_id: chat,
        update: update("Grep", 2, SubagentStatus::Completed),
    };

    assert!(adapter.notes.send(note).await);

    for _ in 0..100 {
        let facts = subagent_of(&page(&client, chat).await);

        if facts.status == SubagentStatus::Completed {
            assert_eq!(facts.steps, ["Read", "Grep"]);
            assert_eq!(facts.summary.as_deref(), Some("CHILD_DONE"));

            return;
        }

        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    panic!("the card stayed running");
}

#[tokio::test]
async fn a_completion_before_the_tool_block_still_ends_completed_after_reload() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let launched = Script::new()
        .session()
        .barrier(Point::MidStream)
        .tool_call(CALL, "Agent", r#"{"description":"Child","prompt":"p"}"#)
        .subagent(update("Read", 1, SubagentStatus::Running))
        .tool_result(CALL, false, "launched");

    adapter.push_script(launched.completed());
    adapter.barriers().arm(Point::MidStream);

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "go").await;
    let note = AdapterNote::ParkedSubagent {
        conversation_id: chat,
        update: update("Grep", 2, SubagentStatus::Completed),
    };

    adapter.barriers().wait_reached(Point::MidStream).await;
    assert!(adapter.notes.send(note).await);
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    adapter.barriers().release(Point::MidStream);

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let facts = subagent_of(&page(&client, chat).await);

    assert_eq!(facts.status, SubagentStatus::Completed);
    assert_eq!(facts.steps, ["Read", "Grep"]);
}
