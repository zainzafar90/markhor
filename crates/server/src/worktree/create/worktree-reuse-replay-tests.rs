use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::write::CreateConversation;

use crate::adapter_select::Adapters;
use crate::conversation::create::CreateContext;
use crate::conversation::project::create_project_chat;
use crate::scripts::runner::ScriptRunner;
use crate::worktree::move_test_world::world;
use crate::worktree::reuse_tests::abandon;
use crate::worktree::row::find_worktree;

#[tokio::test]
async fn concurrent_reuse_retries_replay_the_same_created_chat() {
    let world = world().await;

    abandon(&world).await;

    let id = world.id;

    let project = world
        .ctx
        .store
        .read(move |conn| Ok(find_worktree(conn, id)?.unwrap().project_id))
        .await
        .unwrap();

    let body: CreateConversation = serde_json::from_value(serde_json::json!({
        "conversation_id": ConversationId::new_v7(), "project_id": project,
        "mode": "worktree", "reuse_worktree": id,
    }))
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

    let held = world
        .ctx
        .folders
        .acquire_or_busy(world.folder.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();

    let mut requests = Box::pin(futures::future::join(
        create_project_chat(&context, body.clone(), "continued".into(), None),
        create_project_chat(&context, body, "continued".into(), None),
    ));

    assert!(
        tokio::time::timeout(Duration::from_millis(50), &mut requests)
            .await
            .is_err()
    );

    drop(held);

    let (first, retry) = requests.await;
    let (first, retry) = (first.unwrap(), retry.unwrap());

    assert_eq!(first.conversation_id, retry.conversation_id);
    assert_eq!(first.cwd, retry.cwd);
    assert_eq!(first.worktree_id, retry.worktree_id);
    assert_ne!(first.replayed, retry.replayed);
    assert_eq!(first.cwd, world.folder.to_str().unwrap());
}
