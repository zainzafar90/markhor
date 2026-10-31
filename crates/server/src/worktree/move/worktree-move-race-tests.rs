use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::command::CommandKind;
use markhor_contract::harness::Harness;
use markhor_contract::ids::CommandId;
use markhor_contract::reply::ErrorCode;

use crate::adapter_select::Adapters;
use crate::command::submit::{SubmitContext, submit_command};
use crate::command::text::text_command;
use crate::conversation::folder::chat_folder;
use crate::queue::ready::ready_conversations;
use crate::worktree::move_local::move_to_local;
use crate::worktree::move_test_world::{git, world};

#[tokio::test]
async fn a_run_admitted_mid_move_cannot_lose_its_work() {
    let world = world().await;
    let sibling = world.project.join(".markhor-worktrees/sibling");

    git(
        &world.project,
        &[
            "worktree",
            "add",
            "-qb",
            "markhor/sibling",
            sibling.to_str().unwrap(),
        ],
    );

    let context = SubmitContext {
        store: world.ctx.store.clone(),
        adapters: Arc::new(
            Adapters::new(vec![(Harness::Fake, FakeAdapter::new(Barriers::new()))]).unwrap(),
        ),
        scheduler: Arc::new(tokio::sync::Notify::new()),
        active_runs: Arc::new(crate::dispatch::active_runs::ActiveRuns::default()),
        folders: world.ctx.folders.clone(),
    };

    std::fs::write(world.folder.join("README.md"), "snapshot\n").unwrap();
    world.ctx.barriers.arm(Point::BeforeWorktreeMove);

    let moving = tokio::spawn({
        let ctx = world.ctx.clone();
        let chat = world.chat;

        async move { move_to_local(&ctx, chat).await }
    });

    tokio::time::timeout(
        Duration::from_secs(5),
        world.ctx.barriers.wait_reached(Point::BeforeWorktreeMove),
    )
    .await
    .unwrap();

    let sibling_action = world
        .ctx
        .folders
        .acquire(sibling.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();
    let project_was_exclusive = sibling_action.is_none();

    drop(sibling_action);

    let body = text_command(CommandId::new_v7(), CommandKind::QueueNext, "work".into());
    let admitted = submit_command(&context, world.chat, body).await;
    let expected = if admitted.is_ok() {
        std::fs::write(world.folder.join("README.md"), "admitted work\n").unwrap();

        "admitted work\n"
    } else {
        "snapshot\n"
    };

    world.ctx.barriers.release(Point::BeforeWorktreeMove);
    tokio::time::timeout(Duration::from_secs(5), moving)
        .await
        .unwrap()
        .unwrap()
        .unwrap();

    assert_eq!(
        std::fs::read_to_string(world.project.join("README.md")).unwrap(),
        expected,
        "a move must never delete admitted work"
    );
    assert_eq!(admitted.err().unwrap().code(), ErrorCode::GitBusy);
    assert!(
        project_was_exclusive,
        "moves must also hold the target checkout"
    );
    assert!(!world.folder.exists());

    let chat = world.chat;
    let cwd = world
        .ctx
        .store
        .read(move |conn| {
            assert!(ready_conversations(conn)?.is_empty());

            Ok(chat_folder(conn, chat)?.cwd)
        })
        .await
        .unwrap();

    assert_eq!(cwd, world.project.to_str().unwrap());
}
