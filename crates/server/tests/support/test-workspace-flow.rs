use std::path::{Path, PathBuf};

use markhor_contract::ids::ProjectId;
use serde_json::{Value, json};

use crate::support::client::Client;
use crate::support::workspace::{git, make_repo, new_chat, open_project, worktree_chat};

pub struct WorkspaceFlow {
    pub project: ProjectId,
    pub repo: PathBuf,
    pub published: Value,
}

fn ok(reply: &crate::support::client::HttpReply) -> Value {
    assert!(reply.status < 300, "{}", reply.body);

    reply.value()
}

/* one of every workspace event, through the routes */
pub async fn workspace_flow(client: &Client, home: &Path) -> WorkspaceFlow {
    let bare = home.join("remote.git");
    let cards = home.join("samples/cards");

    std::fs::create_dir_all(&bare).unwrap();
    std::fs::create_dir_all(&cards).unwrap();
    git(&bare, &["init", "-q", "--bare", "-b", "main"]);

    let repo = make_repo(&home.join("site"));

    git(&repo, &["remote", "add", "origin", bare.to_str().unwrap()]);

    let project = open_project(client, &repo).await;
    let references =
        json!({ "references": [{ "path": cards.to_str().unwrap(), "hint": "cards here" }] });

    ok(&client
        .post(&format!("/v1/projects/{project}/update"), &references)
        .await);

    let (chat, created) = worktree_chat(client, project).await;

    std::fs::write(
        Path::new(created["cwd"].as_str().unwrap()).join("page.html"),
        "hi\n",
    )
    .unwrap();

    let published = ok(&client
        .post(&format!("/v1/conversations/{chat}/publish"), &json!({}))
        .await);
    let archive = format!("/v1/conversations/{chat}/archive");

    ok(&client.post(&archive, &json!({})).await);
    ok(&client
        .post(&format!("/v1/conversations/{chat}/unarchive"), &json!({}))
        .await);

    let removed = ok(&client
        .post(&archive, &json!({ "remove_worktree": true }))
        .await);

    assert_eq!(removed["worktree"]["outcome"], "removed", "{removed}");

    let (moving, _) = new_chat(client, project, "in_folder").await;

    ok(&client
        .post(
            &format!("/v1/conversations/{moving}/move-to-worktree"),
            &json!({}),
        )
        .await);
    ok(&client
        .post(
            &format!("/v1/conversations/{moving}/archive"),
            &json!({ "remove_worktree": true }),
        )
        .await);

    let scratch = home.join("scratch-project");

    std::fs::create_dir_all(&scratch).unwrap();

    let gone = open_project(client, &scratch).await;

    ok(&client
        .post(&format!("/v1/projects/{gone}/remove"), &json!({}))
        .await);

    WorkspaceFlow {
        project,
        repo,
        published,
    }
}
