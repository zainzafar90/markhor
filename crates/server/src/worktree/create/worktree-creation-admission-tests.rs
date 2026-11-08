#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::write::CreateConversation;

use crate::adapter_select::Adapters;
use crate::conversation::create::CreateContext;
use crate::conversation::project::create_project_chat;
use crate::scripts::runner::ScriptRunner;
use crate::worktree::move_test_world::world;
use crate::worktree::row::find_worktree;

#[tokio::test]
async fn failed_folder_admission_removes_the_just_created_worktree() {
    let world = world().await;
    let id = world.id;

    let project = world
        .ctx
        .store
        .read(move |conn| Ok(find_worktree(conn, id)?.unwrap().project_id))
        .await
        .unwrap();

    let chat = ConversationId::new_v7();

    let body: CreateConversation = serde_json::from_value(
        serde_json::json!({"conversation_id": chat, "project_id": project, "mode": "worktree"}),
    )
    .unwrap();

    let adapters = Adapters::new(vec![(Harness::Fake, FakeAdapter::new(Barriers::new()))]).unwrap();
    let runner = ScriptRunner::new(world.ctx.store.clone(), world._stop.subscribe());

    let context = CreateContext {
        store: &world.ctx.store,
        data_dir: world._dir.path(),
        adapters: &adapters,
        barriers: &world.ctx.barriers,
        scripts: &runner,
        worktrees: &world.ctx,
    };

    let folder = crate::worktree::add::folder_for(&world.project, chat);

    world.ctx.barriers.arm(Point::AfterWorktreeAdd);

    let (created, ()) = tokio::join!(
        create_project_chat(&context, body, "new".into(), None),
        async {
            world
                .ctx
                .barriers
                .wait_reached(Point::AfterWorktreeAdd)
                .await;

            let held = world
                .ctx
                .folders
                .acquire_or_busy(folder.to_str().unwrap(), Duration::ZERO)
                .await
                .unwrap();

            world.ctx.barriers.release(Point::AfterWorktreeAdd);
            tokio::time::sleep(Duration::from_millis(100)).await;
            drop(held);
        }
    );

    assert_eq!(
        created.err().unwrap().code(),
        markhor_contract::reply::ErrorCode::GitBusy
    );

    assert!(!folder.exists());
    assert!(world.folder.exists());
}
