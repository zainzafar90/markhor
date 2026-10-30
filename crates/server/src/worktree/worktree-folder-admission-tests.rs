#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandKind;
use markhor_contract::harness::Harness;
use markhor_contract::ids::CommandId;

use crate::adapter_select::Adapters;
use crate::command::submit::{SubmitContext, submit_command};
use crate::command::text::text_command;
use crate::worktree::move_test_world::{git, world};

#[tokio::test]
async fn unrelated_folder_admission_and_receipt_replay_ignore_other_locks() {
    let world = world().await;
    let ctx = SubmitContext {
        store: world.ctx.store.clone(),
        adapters: Arc::new(
            Adapters::new(vec![(Harness::Fake, FakeAdapter::new(Barriers::new()))]).unwrap(),
        ),
        scheduler: Arc::new(tokio::sync::Notify::new()),
        active_runs: Arc::new(crate::dispatch::active_runs::ActiveRuns::default()),
        folders: world.ctx.folders.clone(),
    };
    let body = text_command(CommandId::new_v7(), CommandKind::QueueNext, "queued".into());
    let elsewhere = tempfile::tempdir().unwrap();

    git(elsewhere.path(), &["init", "-q"]);

    let other = ctx
        .folders
        .acquire_or_busy(elsewhere.path().to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();
    let first = submit_command(&ctx, world.chat, body.clone())
        .await
        .unwrap();

    assert!(!first.replayed);
    drop(other);

    let held = ctx
        .folders
        .acquire_or_busy(world.folder.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();
    let replay = submit_command(&ctx, world.chat, body).await.unwrap();

    assert!(replay.replayed);
    assert_eq!(replay.receipt.command_id, first.receipt.command_id);
    drop(held);
}

#[tokio::test]
async fn admission_to_a_linked_worktree_refuses_a_main_checkout_operation() {
    let world = world().await;
    let held = world
        .ctx
        .folders
        .acquire_or_busy(world.project.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();
    let admitted = world
        .ctx
        .folders
        .admit_chat(&world.ctx.store, world.chat, None, async { true })
        .await;

    assert_eq!(
        admitted.unwrap_err().code(),
        markhor_contract::reply::ErrorCode::GitBusy
    );
    drop(held);
}

#[tokio::test]
async fn refused_creation_rolls_back_only_the_unrecorded_folder() {
    use crate::worktree::add::{AddRequest, add_worktree};
    use crate::worktree::config::WorktreeConfig;
    use markhor_contract::ids::{ConversationId, ProjectId};

    let world = world().await;
    let added = add_worktree(AddRequest {
        project: &world.project,
        project_id: ProjectId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        title: None,
        base: None,
        config: &WorktreeConfig::default(),
        copy_paths: &[],
    })
    .await
    .unwrap();

    crate::worktree::add_rollback::rollback_created(&world.ctx, &world.project, &added)
        .await
        .unwrap();

    assert!(!std::path::Path::new(&added.folder).exists());
    assert!(world.folder.exists());
}
