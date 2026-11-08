use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use markhor_contract::ids::{ConversationId, ProjectId};

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::snapshot::{Taken, capture};
use crate::checkpoint::store::ProjectStore;

fn git(repo: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(repo)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .status()
        .unwrap();

    assert!(status.success(), "{args:?}");
}

/* only `in` is checked out */
fn sparse_repo(root: &Path, mode: &str) -> PathBuf {
    let repo = root.join("repo");

    std::fs::create_dir_all(repo.join("in")).unwrap();
    std::fs::create_dir_all(repo.join("out")).unwrap();
    git(&repo, &["init", "-q"]);
    std::fs::write(repo.join("in/a.txt"), "a\n").unwrap();
    std::fs::write(repo.join("out/b.txt"), "b\n").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "one"]);
    git(&repo, &["sparse-checkout", "set", mode, "in"]);

    assert!(!repo.join("out/b.txt").exists());

    repo
}

fn store_of(repo: &Path, root: &Path) -> ProjectStore {
    let store = ProjectStore::new(&root.join("checkpoints"), ProjectId::new_v7());

    store
        .prepare(&repo.join(".git/objects"), &repo.join(".git/info/exclude"))
        .unwrap();

    store
}

async fn names(store: &ProjectStore, taken: &Taken, deadline: Deadline) -> Vec<String> {
    let args = ["ls-tree", "-r", "--name-only", &taken.tree];
    let out = GitEnv::bare(store.dir())
        .ok(&args, None, deadline)
        .await
        .unwrap();

    String::from_utf8(out)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

async fn captured(repo: &Path, root: &Path) -> Vec<String> {
    let store = store_of(repo, root);
    let deadline = Deadline::after(Duration::from_secs(60));
    let taken = capture(&store, ConversationId::new_v7(), repo, deadline)
        .await
        .unwrap();

    names(&store, &taken, deadline).await
}

#[tokio::test]
async fn a_sparse_checkout_keeps_tracked_files_outside_the_cone() {
    let dir = tempfile::tempdir().unwrap();
    let repo = sparse_repo(dir.path(), "--cone");

    std::fs::write(repo.join("in/a.txt"), "changed\n").unwrap();

    assert_eq!(captured(&repo, dir.path()).await, ["in/a.txt", "out/b.txt"]);
}

#[tokio::test]
async fn a_sparse_index_capture_keeps_files_outside_the_cone() {
    let dir = tempfile::tempdir().unwrap();
    let repo = sparse_repo(dir.path(), "--cone");

    git(&repo, &["config", "index.sparse", "true"]);
    git(&repo, &["sparse-checkout", "reapply"]);

    assert_eq!(captured(&repo, dir.path()).await, ["in/a.txt", "out/b.txt"]);
}

#[tokio::test]
async fn a_rebuilt_index_keeps_files_outside_a_cone_sparse_checkout() {
    let dir = tempfile::tempdir().unwrap();
    let repo = sparse_repo(dir.path(), "--cone");

    std::fs::write(repo.join(".git/index"), "not an index").unwrap();

    assert_eq!(captured(&repo, dir.path()).await, ["in/a.txt", "out/b.txt"]);
}

#[tokio::test]
async fn a_rebuilt_index_refuses_a_non_cone_sparse_checkout() {
    let dir = tempfile::tempdir().unwrap();
    let repo = sparse_repo(dir.path(), "--no-cone");
    let store = store_of(&repo, dir.path());
    let deadline = Deadline::after(Duration::from_secs(60));

    std::fs::write(repo.join(".git/index"), "not an index").unwrap();

    let taken = capture(&store, ConversationId::new_v7(), &repo, deadline).await;

    assert!(taken.is_err(), "{taken:?}");
}

#[tokio::test]
async fn a_rebuilt_index_of_a_plain_checkout_still_captures_head_files() {
    let dir = tempfile::tempdir().unwrap();
    let repo = sparse_repo(dir.path(), "--cone");

    git(&repo, &["sparse-checkout", "disable"]);
    std::fs::write(repo.join(".git/index"), "not an index").unwrap();

    assert_eq!(captured(&repo, dir.path()).await, ["in/a.txt", "out/b.txt"]);
}
