use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandKind;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, RunId};
use markhor_contract::reply::ErrorCode;

use crate::adapter_select::Adapters;
use crate::command::submit::{SubmitContext, accept, submit_command};
use crate::command::text::text_command;
use crate::dispatch::claim::claim_in_folder;
use crate::queue::ready::ready_conversations;
use crate::worktree::move_local::move_to_local;
use crate::worktree::move_test_world::world;

fn fake_adapters() -> Arc<Adapters> {
    Arc::new(Adapters::new(vec![(Harness::Fake, FakeAdapter::new(Barriers::new()))]).unwrap())
}

#[tokio::test]
async fn queued_receipts_refuse_moves_and_stale_admission_never_claims() {
    let world = world().await;
    let (chat, meta) = (world.chat, world.ctx.store.meta());
    let adapters = fake_adapters();
    let body = text_command(CommandId::new_v7(), CommandKind::QueueNext, "queued".into());
    let first = body.command_id;
    let old_folder = world.folder.to_str().unwrap().to_owned();

    world
        .ctx
        .store
        .write(move |tx| accept(tx, meta, &adapters, chat, &body).map(|_| ()))
        .await
        .unwrap();

    assert_eq!(
        move_to_local(&world.ctx, chat).await.err().unwrap().code(),
        ErrorCode::RunActive
    );
    assert!(world.folder.is_dir());

    let adapters = fake_adapters();
    let new_folder = world.project.to_str().unwrap().to_owned();
    let expected_new = new_folder.clone();

    world
        .ctx
        .store
        .write(move |tx| {
            tx.execute(
                "UPDATE command_states SET status = 'cancelled' WHERE command_id = ?1",
                [first.to_string()],
            )?;
            tx.execute(
                "UPDATE conversations SET cwd = ?2 WHERE conversation_id = ?1",
                rusqlite::params![chat.to_string(), new_folder],
            )?;
            let body = text_command(
                CommandId::new_v7(),
                CommandKind::QueueNext,
                "new folder".into(),
            );

            accept(tx, meta, &adapters, chat, &body).map(|_| ())
        })
        .await
        .unwrap();

    let ready = world
        .ctx
        .store
        .read(|conn| ready_conversations(conn))
        .await
        .unwrap();

    assert_eq!(ready[0].folder, expected_new);

    world
        .ctx
        .store
        .write(move |tx| {
            assert!(
                claim_in_folder(tx, meta, chat, RunId::new_v7(), &[], Some(&old_folder))?.is_none()
            );
            assert_eq!(
                tx.query_row(
                    "SELECT status FROM command_states WHERE status = 'queued'",
                    [],
                    |row| row.get::<_, String>(0)
                )?,
                "queued"
            );
            let claimed =
                claim_in_folder(tx, meta, chat, RunId::new_v7(), &[], Some(&expected_new))?
                    .unwrap();

            assert_eq!(claimed.cwd, expected_new);

            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn accepting_a_command_cannot_straddle_a_move_lock() {
    let world = world().await;
    let context = SubmitContext {
        store: world.ctx.store.clone(),
        adapters: fake_adapters(),
        scheduler: Arc::new(tokio::sync::Notify::new()),
        active_runs: Arc::new(crate::dispatch::active_runs::ActiveRuns::default()),
        folders: world.ctx.folders.clone(),
    };
    let guard = world
        .ctx
        .folders
        .acquire_or_busy(world.folder.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();
    let body = text_command(CommandId::new_v7(), CommandKind::QueueNext, "queued".into());
    let refused = submit_command(&context, world.chat, body.clone()).await;

    assert_eq!(refused.err().unwrap().code(), ErrorCode::GitBusy);
    assert!(
        world
            .ctx
            .store
            .read(|conn| ready_conversations(conn))
            .await
            .unwrap()
            .is_empty()
    );
    drop(guard);
    assert!(submit_command(&context, world.chat, body).await.is_ok());
}
