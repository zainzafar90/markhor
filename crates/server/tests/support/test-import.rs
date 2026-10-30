use std::path::{Path, PathBuf};
use std::sync::Arc;

use markhor_adapter_fake::{FakeAdapter, FakeSession, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{ConversationId, NativeSessionId, ProjectId};
use markhor_contract::session_import::{
    ImportedMessage, ImportedRole, SessionReadiness, SessionRow,
};
use markhor_contract::session_store::SessionTail;
use serde_json::json;

use crate::support::client::{Client, HttpReply};
use crate::support::flow::{send_new, wait_status};
use crate::support::workspace::{make_repo, open_project};

pub const SESSION: &str = "0195d1c6-3b3a-7c12-9f00-0000000000aa";

pub fn messages(count: usize) -> Vec<ImportedMessage> {
    (0..count)
        .map(|index| ImportedMessage {
            role: if index % 2 == 0 {
                ImportedRole::User
            } else {
                ImportedRole::Assistant
            },
            text: format!("imported message {index}"),
        })
        .collect()
}

pub fn fake_session(folder: &Path, id: &str, modified_ms: u64, total: u64) -> FakeSession {
    let shown = messages(usize::try_from(total.min(201)).unwrap());

    FakeSession {
        row: SessionRow {
            native_session_id: NativeSessionId(id.to_owned()),
            title: format!("Session {id}"),
            preview: Some("imported message 0".to_owned()),
            modified_ms,
            size_bytes: 1_000,
            maybe_open: false,
            readiness: SessionReadiness::Ready,
            conversation_id: None,
        },
        folder: folder.to_owned(),
        tail: Ok(SessionTail {
            title: format!("Session {id}"),
            messages: shown,
            total,
            path: folder.join(format!("{id}.jsonl")),
        }),
    }
}

pub async fn import(
    client: &Client,
    project: ProjectId,
    harness: &str,
    id: &str,
    conversation: ConversationId,
) -> HttpReply {
    let body = json!({ "conversation_id": conversation, "harness": harness,
                       "native_session_id": id });

    client
        .post(&format!("/v1/projects/{project}/sessions/import"), &body)
        .await
}

pub async fn project_at(client: &Client, home: &Path, name: &str) -> (ProjectId, PathBuf) {
    let repo = make_repo(&home.join(name));

    (open_project(client, &repo).await, repo)
}

pub async fn agent_project(client: &Client, home: &Path, harness: &str) -> (ProjectId, PathBuf) {
    let repo = make_repo(&home.join(harness));
    let id = ProjectId::new_v7();
    let body = json!({ "project_id": id, "path": repo, "default_harness": harness });

    assert_eq!(client.post("/v1/projects/open", &body).await.status, 201);

    (id, repo)
}

/* an imported chat that then keeps a to-do list */
pub async fn import_flow(client: &Client, adapter: &Arc<FakeAdapter>, home: &Path) {
    let (project, repo) = project_at(client, home, "imported").await;
    let chat = ConversationId::new_v7();
    let todos = json!({ "todos": [{ "content": "Carry on", "status": "in_progress" }] });

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 3));
    assert_eq!(
        import(client, project, "fake", SESSION, chat).await.status,
        201
    );
    adapter.push_script(
        Script::new()
            .session()
            .tool_call("todo-1", "TodoWrite", &todos.to_string())
            .tool_result("todo-1", false, "ok")
            .completed(),
    );

    let command = send_new(client, chat, "continue the imported work").await;

    wait_status(client, chat, command, CommandStatus::Completed).await;
}
