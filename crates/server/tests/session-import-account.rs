#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::ConversationId;
use serde_json::Value;

use support::accounts::{added, start};
use support::import::{SESSION, agent_project, import};
use support::workspace::home;

const LINES: &str = r#"{"cwd":"__CWD__","sessionId":"__ID__","type":"user","message":{"role":"user","content":"Fix the login test"},"uuid":"u1","timestamp":"2026-10-20T09:00:02.000Z"}
{"cwd":"__CWD__","sessionId":"__ID__","type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"On it"}]},"uuid":"u2","timestamp":"2026-10-20T09:00:03.000Z"}
"#;

fn write_session(account: &str, repo: &std::path::Path) {
    let name: String = repo
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let dir = std::path::Path::new(account).join("projects").join(name);

    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(format!("{SESSION}.jsonl")),
        LINES
            .replace("__CWD__", &repo.to_string_lossy())
            .replace("__ID__", SESSION),
    )
    .unwrap();
}

#[tokio::test]
async fn a_session_only_an_account_folder_holds_imports_onto_that_account() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();
    let (project, repo) = agent_project(&client, &home(&world.server), "claude").await;
    let repo = std::fs::canonicalize(repo).unwrap();

    write_session(account["folder"].as_str().unwrap(), &repo);

    let chat = ConversationId::new_v7();
    let reply = import(&client, project, "claude", SESSION, chat).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let list: Value = client.get("/v1/conversations").await.value();
    let row = list["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["conversation_id"] == serde_json::json!(chat))
        .unwrap();

    assert_eq!(row["account_id"], id);
    world.server.stop();
}
