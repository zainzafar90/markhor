use markhor_contract::schedule_run::ScheduleRunState;
use markhor_contract::schedule_task::{ScheduleCreator, SetScheduleEnabled};
use uuid::Uuid;

use crate::schedule::claim::{claim_manual, claim_timer};
use crate::schedule::edit::set_enabled;
use crate::schedule::ops::{WAITING_FOR_OK, create_task};
use crate::schedule::test_rig::{NOW, body, rig};

#[tokio::test]
async fn an_agent_made_task_is_saved_paused_even_when_it_asks_to_be_enabled() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Agent,
        NOW,
    )
    .await
    .unwrap();

    assert!(!view.enabled);
    assert!(view.next_due_at.is_none());
    assert_eq!(view.created_by, ScheduleCreator::Agent);
    assert_eq!(view.paused_reason.as_deref(), Some(WAITING_FOR_OK));
}

#[tokio::test]
async fn an_agent_made_task_cannot_run_or_be_claimed_until_a_person_enables_it() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Agent,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;
    let claimed = store
        .write(move |tx| claim_timer(tx, id, NOW + 900, NOW + 901))
        .await
        .unwrap();
    let manual = store
        .write(move |tx| claim_manual(tx, id, NOW + 901, Uuid::now_v7()))
        .await;

    assert!(claimed.is_none(), "a paused task has no timer");
    assert!(manual.is_err(), "run now needs the person's OK first");

    let on = SetScheduleEnabled {
        expected_version: view.version,
        enabled: true,
    };
    let enabled = set_enabled(&store, id, on, NOW).await.unwrap();

    assert!(enabled.enabled && enabled.paused_reason.is_none());
    assert!(
        store
            .write(move |tx| claim_manual(tx, id, NOW + 5, Uuid::now_v7()))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn skipped_runs_tell_the_person_once_a_day_per_task() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at)
                 VALUES ('stuck', ?1, 1, 'running', 1)",
                [id.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let mut notices = Vec::new();

    for at in [NOW + 900, NOW + 1800, NOW + 90_000] {
        let claim = store
            .write(move |tx| {
                let next: i64 = tx.query_row(
                    "SELECT next_due_at FROM schedule_tasks WHERE task_id = ?1",
                    [id.to_string()],
                    |row| row.get(0),
                )?;

                claim_timer(tx, id, next, at)
            })
            .await
            .unwrap()
            .unwrap();

        assert_eq!(claim.run.state, ScheduleRunState::Skipped);
        notices.push(claim.notice.is_some());
    }

    assert_eq!(notices, [true, false, true]);
}

#[tokio::test]
async fn run_now_never_pings_the_person_who_just_pressed_it() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;

    store
        .write(move |tx| {
            tx.execute(
                "UPDATE conversations SET archived_at = 'then' WHERE conversation_id = ?1",
                [chat.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let claim = store
        .write(move |tx| claim_manual(tx, id, NOW + 5, Uuid::now_v7()))
        .await
        .unwrap();

    assert_eq!(claim.run.state, ScheduleRunState::Skipped);
    assert!(claim.notice.is_none());
}

#[tokio::test]
async fn a_run_now_retry_replays_after_the_run_ended_and_a_new_click_sends_again() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;
    let (click, other) = (Uuid::now_v7(), Uuid::now_v7());
    let first = store
        .write(move |tx| claim_manual(tx, id, NOW + 5, click))
        .await
        .unwrap();

    store
        .write(move |tx| {
            tx.execute(
                "UPDATE schedule_runs SET state = 'done', ended_at = ?1",
                [NOW + 6],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let retry = store
        .write(move |tx| claim_manual(tx, id, NOW + 60, click))
        .await
        .unwrap();
    let next = store
        .write(move |tx| claim_manual(tx, id, NOW + 120, other))
        .await
        .unwrap();

    assert!(first.send && !first.replayed);
    assert!(retry.replayed && !retry.send);
    assert_eq!(retry.run.run_id, first.run.run_id);
    assert!(next.send && next.run.run_id != first.run.run_id);
}
