#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::git_actions::git_post;
use support::git_world::{folder_of, world};
use support::workspace::{git, worktree_chat};

#[tokio::test]
async fn selected_filenames_cannot_expand_into_unselected_paths() {
    let world = world().await;
    let client = &world.client;
    let (chat, created) = worktree_chat(client, world.project).await;
    let folder = folder_of(&created);

    std::fs::write(folder.join("*.txt"), "selected").unwrap();
    std::fs::write(folder.join("private.txt"), "unselected").unwrap();

    let committed = git_post(client, chat, "commit", &json!({ "files": ["*.txt"] })).await;

    assert_eq!(committed.status, 200, "{}", committed.body);
    assert_eq!(
        git(&folder, &["show", "--name-only", "--format=", "HEAD"]),
        "*.txt"
    );
    assert_eq!(git(&folder, &["status", "--porcelain"]), "?? private.txt");
}
