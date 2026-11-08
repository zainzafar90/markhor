#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::{ConversationCreatedReply, CreateConversation};
use serde_json::json;

use crate::adapter_select::Adapters;
use crate::conversation::create::{CreateContext, create_conversation};
use crate::op_error::OpError;
use crate::scripts::runner::ScriptRunner;
use crate::worktree::move_test_world::{World, git, world};
use crate::worktree::row::find_worktree;

async fn create(
    world: &World,
    body: serde_json::Value,
) -> Result<ConversationCreatedReply, OpError> {
    let body: CreateConversation = serde_json::from_value(body).unwrap();
    let adapters = Adapters::new(vec![(Harness::Fake, FakeAdapter::new(Barriers::new()))]).unwrap();
    let scripts = ScriptRunner::new(world.ctx.store.clone(), world._stop.subscribe());
    let context = CreateContext {
        store: &world.ctx.store,
        data_dir: world._dir.path(),
        adapters: &adapters,
        barriers: &world.ctx.barriers,
        scripts: &scripts,
        worktrees: &world.ctx,
    };

    create_conversation(&context, body).await
}

async fn body(world: &World, branch: &str) -> serde_json::Value {
    let id = world.id;
    let project = world
        .ctx
        .store
        .read(move |conn| Ok(find_worktree(conn, id)?.unwrap().project_id))
        .await
        .unwrap();

    json!({
        "conversation_id": ConversationId::new_v7(),
        "project_id": project,
        "mode": "worktree",
        "branch": branch,
    })
}

#[tokio::test]
async fn named_creation_is_atomic_and_replays_after_a_later_rename() {
    let world = world().await;
    let request = body(&world, "fix/login").await;
    let created = create(&world, request.clone()).await.unwrap();
    let folder = std::path::Path::new(&created.cwd);

    assert_eq!(git(folder, &["branch", "--show-current"]), "fix/login");
    assert!(!created.replayed);

    git(folder, &["branch", "-m", "fix/later"]);

    let replayed = create(&world, request.clone()).await.unwrap();

    assert!(replayed.replayed);
    assert_eq!(replayed.conversation_id, created.conversation_id);
    assert_eq!(git(folder, &["branch", "--show-current"]), "fix/later");

    let mut conflict = request;

    conflict["branch"] = json!("fix/different");

    assert_eq!(
        create(&world, conflict).await.unwrap_err().code(),
        ErrorCode::ConversationIdConflict
    );
}

#[tokio::test]
async fn typed_branch_collisions_and_invalid_names_never_create_a_chat() {
    let world = world().await;
    let existing = body(&world, "markhor/test").await;
    let invalid = body(&world, "has space").await;

    for request in [existing, invalid] {
        let chat = request["conversation_id"].as_str().unwrap().to_owned();
        let rejected = create(&world, request).await.unwrap_err();
        let stored = world
            .ctx
            .store
            .read(move |conn| {
                Ok(conn.query_row(
                    "SELECT count(*) FROM conversations WHERE conversation_id = ?1",
                    [chat],
                    |row| row.get::<_, u32>(0),
                )?)
            })
            .await
            .unwrap();

        assert_eq!(rejected.code(), ErrorCode::Invalid);
        assert_eq!(stored, 0);
    }

    assert!(git(&world.project, &["branch", "--list", "markhor/test-2"]).is_empty());
}

#[tokio::test]
async fn a_typed_branch_requires_a_new_worktree() {
    let world = world().await;
    let mut local = body(&world, "fix/local").await;

    local["mode"] = json!("in_folder");

    assert_eq!(
        create(&world, local).await.unwrap_err().code(),
        ErrorCode::Invalid
    );

    let mut reused = body(&world, "fix/reuse").await;

    reused["reuse_worktree"] = json!(world.id);

    assert_eq!(
        create(&world, reused).await.unwrap_err().code(),
        ErrorCode::Invalid
    );

    let scratch = json!({"conversation_id": ConversationId::new_v7(), "branch": "fix/scratch"});

    assert_eq!(
        create(&world, scratch).await.unwrap_err().code(),
        ErrorCode::Invalid
    );
}

#[tokio::test]
async fn a_failing_post_checkout_hook_leaves_no_worktree_or_branch() {
    use std::os::unix::fs::PermissionsExt;

    let world = world().await;
    let hook = world.project.join(".git/hooks/post-checkout");

    std::fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();

    let failed = create(&world, body(&world, "fix/hooked").await)
        .await
        .unwrap_err();

    assert_eq!(failed.code(), ErrorCode::GitFailed);
    assert!(git(&world.project, &["branch", "--list", "fix/hooked"]).is_empty());
    assert!(!git(&world.project, &["worktree", "list"]).contains("fix/hooked"));
}
