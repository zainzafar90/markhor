use tokio::time::{Instant, timeout};

use super::*;

#[path = "dispatch-scheduler-rig.rs"]
mod rig;

#[tokio::test]
async fn delayed_groups_do_not_hold_up_an_unrelated_ready_chat() {
    let (root, ctx) = rig::rig().await;

    for _ in 0..5 {
        rig::queued(&ctx, root.path()).await;
    }

    let ready = ctx
        .store
        .read(|conn| ready_conversations(conn))
        .await
        .unwrap();
    let chats: Vec<_> = ready.iter().map(|chat| chat.id).collect();

    rig::group(&ctx, chats[..2].to_vec(), "first").await;
    rig::group(&ctx, chats[2..4].to_vec(), "second").await;

    let mut starts = StartStagger::default();
    let now = Instant::now();

    starts.started(Some("first"), now);
    starts.started(Some("second"), now);
    ctx.barriers.arm(Point::AfterClaim);

    timeout(
        Duration::from_millis(100),
        dispatch_ready(&ctx, &mut starts),
    )
    .await
    .expect("the pass must not sleep for staggered groups")
    .unwrap();

    for chat in &chats[..4] {
        assert_eq!(rig::status(&ctx, *chat).await, "queued");
    }

    assert_eq!(rig::status(&ctx, chats[4]).await, "dispatching");
}

#[tokio::test]
async fn a_staggered_chat_wakes_without_another_notification() {
    let (root, ctx) = rig::rig().await;
    let (_, second) = rig::grouped_pair(&ctx, root.path()).await;

    let (shutdown, receiver) = watch::channel(false);
    let started = Instant::now();
    let task = tokio::spawn(run_scheduler(ctx.clone(), receiver));

    timeout(Duration::from_secs(2), async {
        while rig::status(&ctx, second).await == "queued" {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the scheduler must wake at the next eligible time");

    assert!(started.elapsed() >= Duration::from_millis(300));

    shutdown.send(true).unwrap();
    task.await.unwrap();
}

#[tokio::test]
async fn shutdown_during_a_stagger_does_not_wait_for_the_group() {
    let (root, ctx) = rig::rig().await;
    let (_, second) = rig::grouped_pair(&ctx, root.path()).await;
    ctx.barriers.arm(Point::AfterClaimAdmission);

    let (shutdown, receiver) = watch::channel(false);
    let task = tokio::spawn(run_scheduler(ctx.clone(), receiver));

    ctx.barriers.wait_reached(Point::AfterClaimAdmission).await;
    ctx.barriers.release(Point::AfterClaimAdmission);
    tokio::task::yield_now().await;
    shutdown.send(true).unwrap();

    timeout(Duration::from_millis(100), task)
        .await
        .expect("shutdown must interrupt a stagger")
        .unwrap();

    assert_eq!(rig::status(&ctx, second).await, "queued");
}

#[tokio::test]
async fn a_new_ready_chat_wakes_the_scheduler_during_a_stagger() {
    let (root, ctx) = rig::rig().await;
    let (first, second) = rig::grouped_pair(&ctx, root.path()).await;
    let (shutdown, receiver) = watch::channel(false);
    let task = tokio::spawn(run_scheduler(ctx.clone(), receiver));

    timeout(Duration::from_secs(1), async {
        while rig::status(&ctx, first).await == "queued" {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();

    let unrelated = rig::queued(&ctx, root.path()).await;

    ctx.scheduler.notify_one();

    timeout(Duration::from_millis(100), async {
        while rig::status(&ctx, unrelated).await == "queued" {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("new work must interrupt a stagger");

    assert_eq!(rig::status(&ctx, second).await, "queued");

    shutdown.send(true).unwrap();
    task.await.unwrap();
}
