use std::path::{Path, PathBuf};
use std::process::Command;

use markhor_contract::ids::{ConversationId, ProjectId};
use serde_json::{Value, json};

use crate::support::client::{Client, HttpReply};
use crate::support::server::TestServer;

/* identity flags keep tests off the box config */
pub fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=Markhor Test",
            "-c",
            "user.email=test@markhor.invalid",
        ])
        .args(args)
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

pub fn home(server: &TestServer) -> PathBuf {
    std::fs::canonicalize(server.data_dir.join("home")).unwrap()
}

/* a repo with one commit on main */
pub fn make_repo(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    std::fs::write(dir.join("README.md"), "hello\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "first"]);

    std::fs::canonicalize(dir).unwrap()
}

pub async fn open_project(client: &Client, path: &Path) -> ProjectId {
    let id = ProjectId::new_v7();
    let body =
        json!({ "project_id": id, "path": path.to_str().unwrap(), "default_harness": "fake" });
    let reply = client.post("/v1/projects/open", &body).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    id
}

pub async fn new_chat(
    client: &Client,
    project: ProjectId,
    mode: &str,
) -> (ConversationId, HttpReply) {
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "project_id": project, "mode": mode });

    (id, client.post("/v1/conversations", &body).await)
}

pub async fn worktree_chat(client: &Client, project: ProjectId) -> (ConversationId, Value) {
    let (id, reply) = new_chat(client, project, "worktree").await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    (id, reply.value())
}

pub async fn worktrees(client: &Client, project: ProjectId) -> Value {
    let reply = client
        .get(&format!("/v1/worktrees?project_id={project}"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

pub async fn wait_worktree_counts(
    client: &Client,
    project: ProjectId,
    dirty: u32,
    ahead: u32,
) -> Value {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);

    loop {
        let list = worktrees(client, project).await;
        let row = only(&list);

        if row["uncommitted"] == json!(dirty) && row["unpushed"] == json!(ahead) {
            return list;
        }

        assert!(
            std::time::Instant::now() < deadline,
            "counts never settled: {list}"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

pub fn only(list: &Value) -> &Value {
    let rows = list["worktrees"].as_array().unwrap();

    assert_eq!(rows.len(), 1, "{list}");

    &rows[0]
}

pub fn error_code(reply: &HttpReply) -> String {
    reply.value()["error"].as_str().unwrap_or("").to_owned()
}
