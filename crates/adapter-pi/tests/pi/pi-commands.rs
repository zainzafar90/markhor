use std::time::Duration;

use markhor_contract::adapter::Adapter;
use markhor_contract::agent_commands::AgentCommandKind;

use crate::fake_pi::{fake, fast_timeouts};

#[tokio::test]
async fn get_commands_lists_prompts_and_skills_without_a_session_or_prompt() {
    let pi = fake("commands", "text-turn.jsonl");
    let adapter = pi.adapter(fast_timeouts());
    let reply = adapter.probe_commands(&pi.cwd);
    let commands = tokio::time::timeout(Duration::from_secs(15), reply)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let names: Vec<&str> = commands.iter().map(|c| c.name.as_str()).collect();
    let sent = pi.logged("stdin");

    assert_eq!(names, ["compact", "fix-tests", "skill:pdf"]);
    assert_eq!(commands[2].kind, AgentCommandKind::Skill);
    assert!(pi.args().contains(&"--no-session".to_owned()));
    assert!(sent.contains(r#""type":"get_commands""#), "{sent}");
    assert!(!sent.contains(r#""type":"prompt""#), "{sent}");
}
