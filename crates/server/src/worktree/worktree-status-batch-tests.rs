use super::{parse_count, unpushed_counts};

use std::sync::Arc;
use tokio::sync::Semaphore;

use crate::worktree::move_test_world::{git, world};
use crate::worktree::row::find_worktree;

#[test]
fn upstream_counts_take_precedence_over_base_and_gone_is_unknown() {
    assert_eq!(parse_count("a\t\t\t3 2"), Some(("a", Some(3))));
    assert_eq!(
        parse_count("a\torigin/a\tahead 2, behind 1\t8 4"),
        Some(("a", Some(2)))
    );
    assert_eq!(
        parse_count("a\torigin/a\tbehind 1\t8 4"),
        Some(("a", Some(0)))
    );
    assert_eq!(parse_count("a\torigin/a\tgone\t8 4"), Some(("a", None)));
}

#[tokio::test]
async fn batch_counts_follow_real_branch_commits_and_missing_bases_are_unknown() {
    let world = world().await;
    let id = world.id;
    let mut record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    git(&world.project, &["tag", "markhor/test"]);

    assert_eq!(
        unpushed_counts(&[record.clone()], Arc::new(Semaphore::new(8))).await[&id],
        Some(0)
    );

    std::fs::write(world.folder.join("feature"), "done\n").unwrap();
    git(&world.folder, &["add", "-A"]);
    git(&world.folder, &["commit", "-qm", "feature"]);

    assert_eq!(
        unpushed_counts(&[record.clone()], Arc::new(Semaphore::new(8))).await[&id],
        Some(1)
    );

    record.base_branch = "missing".into();

    assert_eq!(
        unpushed_counts(&[record], Arc::new(Semaphore::new(8))).await[&id],
        None
    );
}
#[tokio::test]
async fn older_git_fallback_returns_real_counts_and_preserves_unknown() {
    let world = world().await;
    let id = world.id;
    let mut record = world
        .ctx
        .store
        .read(move |conn| find_worktree(conn, id))
        .await
        .unwrap()
        .unwrap();

    std::fs::write(world.folder.join("feature"), "done").unwrap();
    git(&world.folder, &["add", "-A"]);
    git(&world.folder, &["commit", "-qm", "feature"]);

    assert_eq!(
        super::counts_for_version(&[record.clone()], Arc::new(Semaphore::new(8)), false).await[&id],
        Some(1)
    );

    git(&world.project, &["remote", "add", "origin", "/nonexistent"]);
    git(
        &world.project,
        &["config", "branch.markhor/test.remote", "origin"],
    );
    git(
        &world.project,
        &["config", "branch.markhor/test.merge", "refs/heads/gone"],
    );

    assert_eq!(
        super::counts_for_version(&[record.clone()], Arc::new(Semaphore::new(8)), false).await[&id],
        None
    );
    git(
        &world.project,
        &["config", "--remove-section", "branch.markhor/test"],
    );

    record.base_branch = "missing".into();

    assert_eq!(
        super::counts_for_version(&[record], Arc::new(Semaphore::new(8)), false).await[&id],
        None
    );
}
