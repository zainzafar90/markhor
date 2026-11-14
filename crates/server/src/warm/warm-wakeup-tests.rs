use std::time::{Duration, Instant};

use markhor_contract::adapter::Adapter;
use markhor_contract::background_task::WAKEUP_GRACE_MS;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::warm::{WarmCap, WarmChatsSettings};

use crate::attachment::test_kit::chat;
use crate::background::tasks::now_ms;
use crate::warm::policy::{IDLE_TIMEOUT, WAKEUP_PIN, WarmCandidate, idle_past, over_cap};
use crate::warm::reaper::tests::{park_one, warm_chats};

const HOUR_MS: u64 = 60 * 60 * 1000;

/* parks one agent whose chat exists and whose wake-up is due later */
async fn waiting(
    dir: &std::path::Path,
    due_in_ms: u64,
) -> (
    std::sync::Arc<super::chats::WarmChats>,
    std::sync::Arc<markhor_adapter_fake::FakeAdapter>,
    ConversationId,
) {
    let (warm, fake) = warm_chats(dir).await;
    let id = park_one(&warm, &fake).await;

    warm.store
        .write(move |tx| {
            chat(tx, id);

            Ok(())
        })
        .await
        .unwrap();
    warm.store
        .background_tasks()
        .set_wakeup(id, Harness::Fake, Some(now_ms() + due_in_ms));

    (warm, fake, id)
}

async fn notices(warm: &super::chats::WarmChats, id: ConversationId) -> i64 {
    warm.store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT COUNT(*) FROM blocks WHERE conversation_id = ?1 AND kind = 'notice'",
                [id.to_string()],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn a_pending_wakeup_outlives_the_idle_timeout_and_a_cleared_one_does_not() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake, id) = waiting(dir.path(), HOUR_MS).await;
    let parked = Instant::now();

    warm.reap(parked + IDLE_TIMEOUT + Duration::from_secs(1))
        .await;
    assert_eq!(fake.warm_chats(), vec![id], "the wake-up was reaped");

    warm.store
        .background_tasks()
        .set_wakeup(id, Harness::Fake, None);
    warm.reap(parked + IDLE_TIMEOUT + Duration::from_secs(1))
        .await;

    assert!(fake.warm_chats().is_empty());
    assert_eq!(notices(&warm, id).await, 0, "a cleared wake-up is no loss");
}

#[tokio::test]
async fn the_hard_ceiling_ends_a_pending_wakeup_and_leaves_a_note() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake, id) = waiting(dir.path(), 3 * HOUR_MS).await;
    let parked = Instant::now();

    warm.reap(parked + WAKEUP_PIN - Duration::from_secs(60))
        .await;
    assert_eq!(fake.warm_chats(), vec![id]);

    warm.reap(parked + WAKEUP_PIN + Duration::from_secs(1))
        .await;

    assert!(fake.warm_chats().is_empty());
    assert_eq!(notices(&warm, id).await, 1);
    assert_eq!(warm.store.background_tasks().wakeup(id), None);
}

#[tokio::test]
async fn a_wakeup_far_past_its_time_no_longer_holds_the_agent() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake, id) = waiting(dir.path(), 0).await;
    let late = now_ms().saturating_sub(WAKEUP_GRACE_MS + 1);

    warm.store
        .background_tasks()
        .set_wakeup(id, Harness::Fake, Some(late));
    warm.reap(Instant::now() + IDLE_TIMEOUT + Duration::from_secs(1))
        .await;

    assert!(fake.warm_chats().is_empty());
    assert_eq!(notices(&warm, id).await, 0, "a stale wake-up is no news");
}

#[tokio::test]
async fn a_server_restart_ends_the_agent_and_leaves_the_note() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake, id) = waiting(dir.path(), HOUR_MS).await;

    warm.drain().await;

    assert!(fake.warm_chats().is_empty());
    assert_eq!(notices(&warm, id).await, 1);
}

fn candidate(age: u64, wakeup: bool, base: Instant) -> WarmCandidate {
    WarmCandidate {
        conversation_id: ConversationId::new_v7(),
        generation: 0,
        busy: false,
        wakeup,
        last_seen: base - Duration::from_secs(age),
    }
}

fn settings() -> WarmChatsSettings {
    WarmChatsSettings {
        enabled: true,
        cap: WarmCap::Two,
    }
}

#[test]
fn at_the_cap_the_oldest_agent_without_a_wakeup_goes_first() {
    let base = Instant::now() + Duration::from_secs(100_000);
    let waiting_oldest = candidate(900, true, base);
    let plain = candidate(100, false, base);
    let waiting_newer = candidate(50, true, base);
    let all = [waiting_oldest, plain, waiting_newer];
    let out = over_cap(&all, settings());

    assert_eq!(out, vec![(plain.conversation_id, 0)]);
}

#[test]
fn when_every_agent_waits_the_oldest_wakeup_is_dropped() {
    let base = Instant::now() + Duration::from_secs(100_000);
    let all = [
        candidate(50, true, base),
        candidate(900, true, base),
        candidate(100, true, base),
    ];
    let out = over_cap(&all, settings());

    assert_eq!(out, vec![(all[1].conversation_id, 0)]);
}

#[test]
fn the_idle_rule_gives_a_waiting_agent_the_ceiling_not_the_idle_limit() {
    let base = Instant::now() + Duration::from_secs(100_000);
    let one = candidate(IDLE_TIMEOUT.as_secs() + 1, true, base);

    assert!(idle_past(&[one], base).is_empty());
    assert_eq!(
        idle_past(&[candidate(WAKEUP_PIN.as_secs(), true, base)], base).len(),
        1
    );
}
