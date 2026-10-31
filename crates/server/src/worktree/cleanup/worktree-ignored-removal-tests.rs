#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::worktree::{KeepReason, RemoveOutcome};
use markhor_contract::worktree_edit::ForceRemove;

use crate::worktree::force::force_remove;
use crate::worktree::guards::Rules;
use crate::worktree::move_test_world::world;
use crate::worktree::remove::remove_worktree;

#[tokio::test]
async fn ordinary_removal_preserves_unique_ignored_files() {
    let world = world().await;

    std::fs::write(world.folder.join(".env"), "UNIQUE=preserve\n").unwrap();

    let result = remove_worktree(&world.ctx, world.id, Rules::Manual)
        .await
        .unwrap();

    assert!(
        matches!(result.outcome, RemoveOutcome::Kept { reasons } if reasons.contains(&KeepReason::UncommittedChanges))
    );
    assert_eq!(
        std::fs::read_to_string(world.folder.join(".env")).unwrap(),
        "UNIQUE=preserve\n"
    );
    assert!(!world.project.join(".env").exists());
}

#[tokio::test]
async fn forced_removal_refuses_ignored_files_even_with_zero_count_confirmation() {
    let world = world().await;

    std::fs::write(world.folder.join(".env"), "UNIQUE=preserve\n").unwrap();

    let confirmed = ForceRemove {
        confirmation: Some("markhor/test".into()),
        uncommitted: 0,
        unpushed: 0,
    };
    let result = force_remove(&world.ctx, world.id, confirmed).await;
    let error =
        result.expect_err("ignored files cannot be discarded through zero-count confirmation");

    assert!(error.to_string().contains("ignored files"));
    assert!(error.to_string().contains("preserve"));
    assert_eq!(
        std::fs::read_to_string(world.folder.join(".env")).unwrap(),
        "UNIQUE=preserve\n"
    );
    assert!(!world.project.join(".env").exists());
}
