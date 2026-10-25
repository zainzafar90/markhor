use std::time::Duration;

use zenro_contract::adapter::{Adapter, ProbeError};

use crate::fake_claude::{fake, fast_timeouts};

#[tokio::test]
async fn the_command_list_comes_from_the_initialize_handshake_without_a_prompt() {
    let claude = fake("replay", "commands-initialize.jsonl");
    let adapter = claude.adapter(fast_timeouts());
    let reply = adapter.probe_commands(&claude.cwd);
    let commands = tokio::time::timeout(Duration::from_secs(15), reply)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let names: Vec<&str> = commands.iter().map(|c| c.name.as_str()).collect();
    let sent = claude.logged("stdin");

    assert_eq!(names, ["compact", "review-pr"]);
    assert!(sent.contains(r#""subtype":"initialize""#), "{sent}");
    assert!(!sent.contains(r#""type":"user""#), "{sent}");
}

#[tokio::test]
async fn a_claude_that_exits_without_answering_is_a_failure() {
    let claude = fake("silent", "commands-initialize.jsonl");
    let adapter = claude.adapter(fast_timeouts());
    let reply = adapter.probe_commands(&claude.cwd);
    let answer = tokio::time::timeout(Duration::from_secs(15), reply)
        .await
        .unwrap()
        .unwrap();

    assert!(matches!(answer, Err(ProbeError::Failed(_))), "{answer:?}");
}
