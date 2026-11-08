use std::path::PathBuf;

use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use crate::support::pull_requests::{PrWorld, view_json};
use crate::support::workspace::git;

/* new commit pushed as pr head ref */
pub fn push_head(world: &PrWorld, parent: &str, note: &str, also_branch: bool) -> String {
    let repo = &world.world.repo;
    let bare = world.world.bare.to_str().unwrap();

    git(repo, &["checkout", "-q", "-B", "scratch", parent]);
    std::fs::write(repo.join("pr-note.txt"), format!("{note}\n")).unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "-q", "-m", note]);

    let head = git(repo, &["rev-parse", "HEAD"]);

    git(
        repo,
        &[
            "push",
            "-q",
            "-f",
            bare,
            &format!("{head}:refs/pull/12/head"),
        ],
    );

    if also_branch {
        git(
            repo,
            &[
                "push",
                "-q",
                "-f",
                bare,
                &format!("{head}:refs/heads/feature"),
            ],
        );
    }

    git(repo, &["checkout", "-q", "main"]);
    world.write("view-12.json", &view_json(12, &head));

    head
}

pub async fn open(world: &PrWorld, chat: ConversationId, head: &str) -> Value {
    let path = format!("/v1/projects/{}/prs/12/chat", world.project());
    let body = json!({ "conversation_id": chat, "head": head });
    let reply = world.world.binary.client.post(&path, &body).await;

    assert!(reply.status == 200 || reply.status == 201, "{}", reply.body);

    reply.value()
}

pub async fn archive(world: &PrWorld, chat: ConversationId) {
    let path = format!("/v1/conversations/{chat}/archive");

    world.world.binary.client.post(&path, &json!({})).await;
}

pub fn folder_of(created: &Value) -> PathBuf {
    PathBuf::from(created["cwd"].as_str().unwrap())
}
