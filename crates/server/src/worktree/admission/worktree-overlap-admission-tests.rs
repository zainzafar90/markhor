use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandKind;
use markhor_contract::harness::Harness;
use markhor_contract::ids::CommandId;
use markhor_contract::reply::ErrorCode;

use crate::adapter_select::Adapters;
use crate::command::submit::{SubmitContext, submit_command};
use crate::command::text::text_command;
use crate::schedule::send_retry::retry_send;
use crate::worktree::move_test_world::world;

#[tokio::test]
async fn overlapping_operations_refuse_admission_in_both_directions() {
    let dir = tempfile::tempdir().unwrap();
    let parent = dir.path().to_str().unwrap();
    let child = dir.path().join("worktree");
    let child = child.to_str().unwrap();
    let folders =
        crate::dispatch::folder_locks::FolderLocks::new(Arc::new(tokio::sync::Notify::new()));

    for (held, admitted) in [(parent, child), (child, parent)] {
        let guard = folders.acquire_or_busy(held, Duration::ZERO).await.unwrap();
        let executed = std::cell::Cell::new(false);
        let result = folders
            .admit_folders(async { Ok(vec![admitted.into()]) }, async {
                executed.set(true);
            })
            .await;

        assert_eq!(result.err().unwrap().code(), ErrorCode::GitBusy);
        assert!(!executed.get());
        drop(guard);
    }
}

#[tokio::test]
async fn scheduled_send_waits_for_an_overlapping_lock_and_delivers_once() {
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
    let held = ctx
        .folders
        .acquire_or_busy(world.project.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();
    let attempts = Arc::new(AtomicUsize::new(0));
    let (first, received) = tokio::sync::oneshot::channel();
    let sending = tokio::spawn({
        let attempts = attempts.clone();
        let chat = world.chat;
        let shutdown = world._stop.subscribe();
        let mut first = Some(first);

        async move {
            let body = text_command(
                CommandId::new_v7(),
                CommandKind::QueueNext,
                "scheduled".into(),
            );

            retry_send(&shutdown, Duration::from_millis(1), || {
                let (ctx, body, attempts, first) = (&ctx, body.clone(), &attempts, first.take());

                async move {
                    attempts.fetch_add(1, Ordering::SeqCst);

                    let sent = submit_command(ctx, chat, body).await;

                    if let Some(first) = first {
                        first
                            .send(sent.as_ref().err().map(|error| error.code()))
                            .unwrap();
                    }

                    sent.map(|_| ())
                }
            })
            .await
        }
    });
    let initial = tokio::time::timeout(Duration::from_secs(5), received)
        .await
        .unwrap()
        .unwrap();

    drop(held);
    tokio::time::timeout(Duration::from_secs(5), sending)
        .await
        .unwrap()
        .unwrap()
        .unwrap();

    assert_eq!(initial, Some(ErrorCode::GitBusy));
    assert!(attempts.load(Ordering::SeqCst) >= 2);
    assert_eq!(
        world
            .ctx
            .store
            .read(|conn| {
                Ok(conn.query_row("SELECT COUNT(*) FROM receipts", [], |row| {
                    row.get::<_, i64>(0)
                })?)
            })
            .await
            .unwrap(),
        1
    );
}
