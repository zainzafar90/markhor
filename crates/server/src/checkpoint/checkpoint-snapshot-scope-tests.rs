use std::path::Path;
use std::process::Command;
use std::time::Duration;

use markhor_contract::ids::{ConversationId, ProjectId};

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::snapshot::capture;
use crate::checkpoint::store::ProjectStore;

fn fill(repo: &Path, folder: &str, count: usize) {
    std::fs::create_dir_all(repo.join(folder)).unwrap();

    for at in 0..count {
        std::fs::write(repo.join(format!("{folder}/f{at}.txt")), "x").unwrap();
    }
}

#[tokio::test]
async fn a_subfolder_capture_does_not_spend_its_budget_on_the_rest_of_the_repo() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");

    std::fs::create_dir_all(&repo).unwrap();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success()
    );

    for sibling in ["a1", "a2", "a3"] {
        fill(&repo, sibling, 9_999);
    }

    fill(&repo, "app", 5);

    let store = ProjectStore::new(&dir.path().join("checkpoints"), ProjectId::new_v7());
    let deadline = Deadline::after(Duration::from_secs(60));

    store
        .prepare(&repo.join(".git/objects"), &repo.join(".git/info/exclude"))
        .unwrap();

    let taken = capture(
        &store,
        ConversationId::new_v7(),
        &repo.join("app"),
        deadline,
    )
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

    assert_eq!(String::from_utf8(names).unwrap().lines().count(), 5);
    assert!(taken.skipped.is_empty());
}
