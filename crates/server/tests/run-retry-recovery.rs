#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Script, Step};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::harness::Harness;

use support::flow::{create_conversation, send_new};
use support::handoff::{say, scripted_reply, start};
use support::server::TestServer;
use support::until::until;

fn lost_resume() -> Script {
    Script::new()
        .step(Step::Emit(AdapterEvent::ResumeLost))
        .end(TurnEndStatus::Failed, Some("the agent's session is gone"))
}

#[tokio::test]
async fn a_crash_before_the_fresh_retry_starts_reconciles_against_the_retrys_session() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.push_script(scripted_reply("reply one"));
    say(&client, chat, "one").await;
    agents.claude.push_script(lost_resume());
    agents.claude.push_script(Script::new().hang());
    send_new(&client, chat, "two").await;

    until(Duration::from_secs(15), "no fresh retry", || {
        agents.claude.starts().len() == 3
    })
    .await;
    server.crash();

    let retry = agents.claude.starts().pop().unwrap();
    let server = TestServer::start_harnesses(
        dir.path(),
        vec![
            (Harness::Claude, agents.claude.clone()),
            (Harness::Codex, agents.codex.clone()),
            (Harness::Opencode, agents.opencode.clone()),
        ],
    );

    until(Duration::from_secs(15), "no reconcile", || {
        !agents.claude.reconciles().is_empty()
    })
    .await;

    let asked = agents.claude.reconciles().remove(0);

    assert_eq!(asked.native_session_id, retry.native_session_id);
    assert!(!asked.resume, "the retry starts a new session");
    assert_eq!(
        asked.prompt, retry.text,
        "the retry's brief, not the lost prompt"
    );
    server.stop();
}
