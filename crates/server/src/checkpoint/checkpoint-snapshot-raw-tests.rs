use std::path::Path;
use std::process::Command;
use std::time::Duration;

use markhor_contract::ids::{ConversationId, ProjectId};

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::snapshot::capture;
use crate::checkpoint::store::ProjectStore;

fn git(repo: &Path, args: &[&str]) {
    assert!(
        Command::new("git")
            .args(args)
            .current_dir(repo)
            .status()
            .unwrap()
            .success()
    );
}

#[tokio::test]
async fn attributes_cannot_rewrite_the_bytes_a_snapshot_saves() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");

    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    std::fs::write(
        repo.join(".gitattributes"),
        "*.txt text eol=lf\n*.c ident\n",
    )
    .unwrap();
    std::fs::write(repo.join("crlf.txt"), b"one\r\ntwo\r\n").unwrap();
    std::fs::write(repo.join("id.c"), b"/* $Id: kept by the user $ */\n").unwrap();

    let store = ProjectStore::new(&dir.path().join("checkpoints"), ProjectId::new_v7());
    let deadline = Deadline::after(Duration::from_secs(10));

    store
        .prepare(&repo.join(".git/objects"), &repo.join(".git/info/exclude"))
        .unwrap();

    let taken = capture(&store, ConversationId::new_v7(), &repo, deadline)
        .await
        .unwrap();
    let env = GitEnv::bare(store.dir());

    for (name, raw) in [
        ("crlf.txt", &b"one\r\ntwo\r\n"[..]),
        ("id.c", &b"/* $Id: kept by the user $ */\n"[..]),
    ] {
        let spec = format!("{}:{name}", taken.tree);
        let saved = env
            .ok(&["cat-file", "blob", &spec], None, deadline)
            .await
            .unwrap();

        assert_eq!(saved, raw, "{name} was rewritten on the way in");
    }
}

#[tokio::test]
async fn a_borrowed_index_never_keeps_normalized_blobs() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");

    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["config", "user.email", "a@b.c"]);
    git(&repo, &["config", "user.name", "a"]);
    std::fs::write(repo.join(".gitattributes"), "*.txt text eol=lf\n").unwrap();
    std::fs::write(repo.join("crlf.txt"), b"one\r\ntwo\r\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "base"]);
    tokio::time::sleep(Duration::from_millis(1500)).await;
    git(&repo, &["status", "-s"]);

    let store = ProjectStore::new(&dir.path().join("checkpoints"), ProjectId::new_v7());
    let deadline = Deadline::after(Duration::from_secs(10));
    let taken = capture(&store, ConversationId::new_v7(), &repo, deadline)
        .await
        .unwrap();
    let spec = format!("{}:crlf.txt", taken.tree);
    let saved = GitEnv::bare(store.dir())
        .ok(&["cat-file", "blob", &spec], None, deadline)
        .await
        .unwrap();

    assert_eq!(saved, b"one\r\ntwo\r\n");
}

fn committed_crlf_repo(dir: &Path) -> std::path::PathBuf {
    let repo = dir.join("repo");

    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["config", "user.email", "a@b.c"]);
    git(&repo, &["config", "user.name", "a"]);
    std::fs::write(repo.join(".gitattributes"), "*.txt text eol=lf\n").unwrap();
    std::fs::write(repo.join("crlf.txt"), b"one\r\ntwo\r\n").unwrap();
    std::fs::write(repo.join("gone.txt"), b"bye\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "base"]);

    repo
}

async fn saved(store: &ProjectStore, tree: &str, name: &str, deadline: Deadline) -> Vec<u8> {
    let spec = format!("{tree}:{name}");

    GitEnv::bare(store.dir())
        .ok(&["cat-file", "blob", &spec], None, deadline)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_tracked_file_deleted_before_a_borrowed_capture_still_captures() {
    let dir = tempfile::tempdir().unwrap();
    let repo = committed_crlf_repo(dir.path());

    tokio::time::sleep(Duration::from_millis(1500)).await;
    git(&repo, &["status", "-s"]);
    std::fs::remove_file(repo.join("gone.txt")).unwrap();

    let store = ProjectStore::new(&dir.path().join("checkpoints"), ProjectId::new_v7());
    let deadline = Deadline::after(Duration::from_secs(10));
    let taken = capture(&store, ConversationId::new_v7(), &repo, deadline)
        .await
        .unwrap();
    let env = GitEnv::bare(store.dir());
    let listing = env
        .ok(
            &["ls-tree", "-r", "--name-only", &taken.tree],
            None,
            deadline,
        )
        .await
        .unwrap();

    assert_eq!(
        String::from_utf8_lossy(&listing),
        ".gitattributes\ncrlf.txt\n"
    );
    assert_eq!(
        saved(&store, &taken.tree, "crlf.txt", deadline).await,
        b"one\r\ntwo\r\n"
    );
}

#[tokio::test]
async fn an_index_saved_before_raw_bytes_is_rehashed_once() {
    let dir = tempfile::tempdir().unwrap();
    let repo = committed_crlf_repo(dir.path());
    let store = ProjectStore::new(&dir.path().join("checkpoints"), ProjectId::new_v7());
    let chat = ConversationId::new_v7();
    let deadline = Deadline::after(Duration::from_secs(10));

    store
        .prepare(&repo.join(".git/objects"), &repo.join(".git/info/exclude"))
        .unwrap();
    std::fs::remove_file(store.dir().join("info/raw-index")).unwrap();
    std::fs::copy(repo.join(".git/index"), store.index_of(chat)).unwrap();

    let taken = capture(&store, chat, &repo, deadline).await.unwrap();

    assert_eq!(
        saved(&store, &taken.tree, "crlf.txt", deadline).await,
        b"one\r\ntwo\r\n"
    );
}
