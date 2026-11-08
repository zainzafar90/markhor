#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use support::checkpoint::{files, preview, read, reason, rig, selected_paths, turn, write};
use uuid::Uuid;

#[tokio::test]
async fn editing_a_file_after_preview_requires_a_new_confirmation() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "agent\n")).await;
    let dry = preview(&rig, run).await;

    assert_eq!(dry.status, 200, "{}", dry.body);
    write(&rig.repo, "README.md", "new user edit\n");

    let body = json!({ "request_id": Uuid::now_v7(), "run_id": run, "paths": selected_paths(&dry, &["README.md"]) });
    let reply = rig
        .client
        .post(&format!("/v1/conversations/{}/restore", rig.chat), &body)
        .await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(read(&rig.repo, "README.md"), "new user edit\n");
}

#[tokio::test]
async fn a_file_behind_a_symlinked_folder_is_unavailable_while_the_rest_still_preview() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    write(&rig.repo, "docs/a.md", "user\n");

    let run = turn(&rig, |repo| {
        write(repo, "docs/a.md", "agent\n");
        write(repo, "README.md", "agent\n");
    })
    .await;

    std::fs::remove_dir_all(rig.repo.join("docs")).unwrap();
    std::os::unix::fs::symlink(dir.path().join("elsewhere"), rig.repo.join("docs")).unwrap();

    let dry = preview(&rig, run).await;

    assert_eq!(dry.status, 200, "{}", dry.body);

    let listed = files(&dry);
    let state = |path: &str| {
        listed
            .iter()
            .find(|(name, _, _)| name == path)
            .map(|(_, _, state)| state.clone())
    };

    assert_eq!(state("README.md").as_deref(), Some("clean"), "{listed:?}");
    assert_eq!(
        state("docs/a.md").as_deref(),
        Some("unavailable"),
        "{listed:?}"
    );
    assert_eq!(reason(&dry, "docs/a.md").as_deref(), Some("unreadable"));
    assert_eq!(reason(&dry, "README.md"), None);
}
