#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::checkpoint::{read, restore, rig, turn, undo, write};
use support::recovery::database;
use support::workspace::{new_chat, open_project};
use uuid::Uuid;

#[tokio::test]
async fn a_project_inside_a_repo_restores_and_undoes_in_its_own_folder() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = rig(dir.path()).await;
    let top = rig.repo.clone();

    write(&top, "pkg/lib.rs", "before\n");
    write(&top, "pkg/pkg/lib.rs", "unrelated\n");
    rig.repo = top.join("pkg");
    rig.project = open_project(&rig.client, &rig.repo).await;
    let (chat, reply) = new_chat(&rig.client, rig.project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    rig.chat = chat;

    let run = turn(&rig, |repo| write(repo, "lib.rs", "after\n")).await;
    let request = Uuid::now_v7();
    let reply = restore(&rig, run, request, &["lib.rs"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(read(&rig.repo, "lib.rs"), "before\n");
    assert_eq!(read(&rig.repo, "pkg/lib.rs"), "unrelated\n");

    let reply = undo(&rig, request).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(read(&rig.repo, "lib.rs"), "after\n");
    assert_eq!(read(&rig.repo, "pkg/lib.rs"), "unrelated\n");
}

#[tokio::test]
async fn a_nested_legacy_snapshot_without_a_folder_identity_cannot_authorize_mutation() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = rig(dir.path()).await;
    let top = rig.repo.clone();

    write(&top, "pkg/lib.rs", "before\n");
    rig.repo = top.join("pkg");
    rig.project = open_project(&rig.client, &rig.repo).await;
    let (chat, reply) = new_chat(&rig.client, rig.project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    rig.chat = chat;

    let run = turn(&rig, |repo| write(repo, "lib.rs", "after\n")).await;

    database(dir.path())
        .execute("UPDATE checkpoints SET scope_cwd = NULL", [])
        .unwrap();

    let reply = restore(&rig, run, Uuid::now_v7(), &["lib.rs"]).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(read(&rig.repo, "lib.rs"), "after\n");
}

#[tokio::test]
async fn a_legacy_snapshot_taken_at_the_repository_root_still_restores() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "after\n")).await;

    database(dir.path())
        .execute("UPDATE checkpoints SET scope_cwd = NULL", [])
        .unwrap();

    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(read(&rig.repo, "README.md"), "hello\n");
}

#[tokio::test]
async fn undo_cannot_reinterpret_safety_paths_after_the_chat_folder_changes() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    write(&rig.repo, "pkg/lib.rs", "before\n");
    write(&rig.repo, "pkg/pkg/lib.rs", "unrelated\n");

    let run = turn(&rig, |repo| write(repo, "pkg/lib.rs", "after\n")).await;
    let request = Uuid::now_v7();
    let reply = restore(&rig, run, request, &["pkg/lib.rs"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    database(dir.path())
        .execute(
            "UPDATE conversations SET cwd = ?1 WHERE conversation_id = ?2",
            rusqlite::params![rig.repo.join("pkg").to_str().unwrap(), rig.chat.to_string()],
        )
        .unwrap();

    let reply = undo(&rig, request).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(read(&rig.repo, "pkg/lib.rs"), "before\n");
    assert_eq!(read(&rig.repo, "pkg/pkg/lib.rs"), "unrelated\n");
}

#[tokio::test]
async fn changing_the_chat_folder_cannot_reinterpret_saved_paths() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    write(&rig.repo, "pkg/lib.rs", "before\n");
    write(&rig.repo, "pkg/pkg/lib.rs", "unrelated\n");

    let run = turn(&rig, |repo| write(repo, "pkg/lib.rs", "after\n")).await;

    database(dir.path())
        .execute(
            "UPDATE conversations SET cwd = ?1 WHERE conversation_id = ?2",
            rusqlite::params![rig.repo.join("pkg").to_str().unwrap(), rig.chat.to_string()],
        )
        .unwrap();

    let reply = restore(&rig, run, Uuid::now_v7(), &["pkg/lib.rs"]).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(read(&rig.repo, "pkg/lib.rs"), "after\n");
    assert_eq!(read(&rig.repo, "pkg/pkg/lib.rs"), "unrelated\n");
}
