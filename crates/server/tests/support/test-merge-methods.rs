use std::path::{Path, PathBuf};

use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use crate::support::git_actions::{GhWorld, git_post, serve_with_gh};
use crate::support::workspace::worktree_chat;

pub const NO_SQUASH: &str = r#"{"nameWithOwner":"zain/site","mergeCommitAllowed":true,"squashMergeAllowed":false,"rebaseMergeAllowed":true}"#;
pub const ALL: &str = r#"{"nameWithOwner":"zain/site","mergeCommitAllowed":true,"squashMergeAllowed":true,"rebaseMergeAllowed":true}"#;
pub const NO_REBASE: &str = r#"{"nameWithOwner":"zain/site","mergeCommitAllowed":true,"squashMergeAllowed":true,"rebaseMergeAllowed":false}"#;

pub struct Setup {
    pub _dirs: (tempfile::TempDir, tempfile::TempDir),
    pub world: GhWorld,
}

pub async fn setup() -> Setup {
    let dirs = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(dirs.0.path(), dirs.1.path()).await;

    Setup { _dirs: dirs, world }
}

pub fn set_repo(world: &GhWorld, json: &str) {
    std::fs::write(world.gh.state.join("repo.json"), json).unwrap();
}

pub async fn chat_with_open_pr(world: &GhWorld) -> ConversationId {
    let client = &world.binary.client;
    let (chat, created) = worktree_chat(client, world.project).await;
    let folder: PathBuf = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();

    std::fs::write(folder.join("a.txt"), "a\n").unwrap();

    for action in ["commit", "push", "pr"] {
        let reply = git_post(client, chat, action, &json!({})).await;

        assert_eq!(reply.status, 200, "{action}: {}", reply.body);
    }

    chat
}

pub async fn options(world: &GhWorld, chat: ConversationId) -> Value {
    let url = format!("/v1/conversations/{chat}/git/merge-options");
    let reply = world.binary.client.get(&url).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}
