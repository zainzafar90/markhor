use std::path::{Path, PathBuf};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::{ConversationId, ProjectId};
use serde_json::Value;
use serde_json::json;

use crate::support::client::Client;
use crate::support::git_actions::{git_post, repo_with_remote};
use crate::support::server::TestServer;
use crate::support::workspace::{open_project, worktree_chat};

/* a project with a local bare origin named origin */
pub struct World {
    pub _dir: tempfile::TempDir,
    pub server: TestServer,
    pub client: Client,
    pub repo: PathBuf,
    pub bare: PathBuf,
    pub project: ProjectId,
}

pub async fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;

    World {
        _dir: dir,
        server,
        client,
        repo,
        bare,
        project,
    }
}

pub fn folder_of(created: &Value) -> PathBuf {
    Path::new(created["cwd"].as_str().unwrap()).to_path_buf()
}

/* a worktree chat with one file committed */
pub async fn committed_chat(world: &World) -> (ConversationId, PathBuf) {
    let (chat, created) = worktree_chat(&world.client, world.project).await;
    let folder = folder_of(&created);

    std::fs::write(folder.join("a.txt"), "a\n").unwrap();
    assert_eq!(
        git_post(&world.client, chat, "commit", &json!({}))
            .await
            .status,
        200
    );

    (chat, folder)
}
