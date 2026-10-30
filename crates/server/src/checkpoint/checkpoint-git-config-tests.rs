use std::path::Path;
use std::process::Command;
use std::time::Duration;

use markhor_contract::ids::{ConversationId, ProjectId};

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::snapshot::capture;
use crate::checkpoint::store::ProjectStore;

async fn saved_names(root: &Path) -> String {
    let repo = root.join("repo");

    std::fs::create_dir_all(&repo).unwrap();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success()
    );
    std::fs::write(repo.join("secret.env"), "TOKEN=private\n").unwrap();
    std::fs::write(repo.join("keep.txt"), "kept\n").unwrap();

    let store = ProjectStore::new(&root.join("checkpoints"), ProjectId::new_v7());
    let deadline = Deadline::after(Duration::from_secs(10));

    store
        .prepare(&repo.join(".git/objects"), &repo.join(".git/info/exclude"))
        .unwrap();

    let taken = capture(&store, ConversationId::new_v7(), &repo, deadline)
        .await
        .unwrap();
    let names = GitEnv::bare(store.dir())
        .ok(
            &["ls-tree", "-r", "--name-only", &taken.tree],
            None,
            deadline,
        )
        .await
        .unwrap();

    String::from_utf8(names).unwrap()
}

#[tokio::test]
async fn a_file_the_users_global_excludes_ignore_is_never_captured() {
    let marker = "MARKHOR_CHECKPOINT_GLOBAL_EXCLUDE_TEST";

    if let Some(root) = std::env::var_os(marker) {
        let names = saved_names(Path::new(&root)).await;

        assert!(names.lines().any(|name| name == "keep.txt"), "{names}");
        assert!(!names.lines().any(|name| name == "secret.env"), "{names}");

        return;
    }

    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let ignore = dir.path().join("global-ignore");

    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(&ignore, "secret.env\n").unwrap();
    std::fs::write(
        home.join(".gitconfig"),
        format!("[core]\n\texcludesFile = {}\n", ignore.display()),
    )
    .unwrap();

    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "checkpoint::git_config_tests::a_file_the_users_global_excludes_ignore_is_never_captured",
            "--nocapture",
        ])
        .env(marker, dir.path())
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", dir.path().join("xdg"))
        .env_remove("GIT_CONFIG_GLOBAL")
        .status()
        .unwrap();

    assert!(status.success());
}
