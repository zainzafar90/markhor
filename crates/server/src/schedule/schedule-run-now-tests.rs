use std::time::Duration;

use markhor_contract::schedule_task::ScheduleCreator;
use rusqlite::params;
use uuid::Uuid;

use crate::schedule::claim::{claim_manual, claim_timer};
use crate::schedule::ops::create_task;
use crate::schedule::run_now::claim_then_launch;
use crate::schedule::run_row::prune_runs;
use crate::schedule::test_rig::{NOW, body, rig};

async fn task_in_a_rig() -> (
    tempfile::TempDir,
    crate::store::handle::Store,
    markhor_contract::ids::ScheduleTaskId,
) {
    let (dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, true),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();

    (dir, store, view.task_id)
}

#[tokio::test]
async fn two_clicks_in_one_second_each_get_their_own_run_and_each_retry_finds_its_own() {
    let (_dir, store, id) = task_in_a_rig().await;
    let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
    let (a, b, again) = store
        .write(move |tx| {
            let a = claim_manual(tx, id, NOW + 5, first)?;
            let b = claim_manual(tx, id, NOW + 5, second)?;
            let again = claim_manual(tx, id, NOW + 90, second)?;

            Ok((a, b, again))
        })
        .await
        .unwrap();

    assert!(a.send);
    assert_ne!(
        a.run.run_id, b.run.run_id,
        "the second click was folded into the first"
    );
    assert!(again.replayed && !again.send);
    assert_eq!(again.run.run_id, b.run.run_id);
}

#[tokio::test]
async fn a_clicks_run_is_still_found_after_the_history_is_pruned() {
    let (_dir, store, id) = task_in_a_rig().await;
    let click = Uuid::now_v7();
    let first = store
        .write(move |tx| claim_manual(tx, id, NOW, click))
        .await
        .unwrap();

    store
        .write(move |tx| {
            tx.execute(
                "UPDATE schedule_runs SET state = 'done', ended_at = ?1 WHERE operation_id IS NOT NULL",
                [NOW + 1],
            )?;

            for due in (NOW + 10)..(NOW + 1_020) {
                tx.execute(
                    "INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at, ended_at)
                     VALUES (hex(randomblob(8)), ?1, ?2, 'skipped', ?2, ?2)",
                    params![id.to_string(), due],
                )?;
            }

            prune_runs(tx, id, NOW + 60 * 86_400)
        })
        .await
        .unwrap();

    let retry = store
        .write(move |tx| claim_manual(tx, id, NOW + 61 * 86_400, click))
        .await
        .unwrap();

    assert!(retry.replayed && !retry.send, "the old click ran again");
    assert_eq!(retry.run.run_id, first.run.run_id);
}

#[tokio::test]
async fn the_launch_follows_the_commit_even_when_the_request_is_dropped() {
    let (_dir, store, id) = task_in_a_rig().await;
    let (sender, mut launched) = tokio::sync::mpsc::unbounded_channel();
    let request = tokio::spawn({
        let store = store.clone();

        async move {
            claim_then_launch(&store, id, NOW, Uuid::now_v7(), move |claim| {
                let _ = sender.send(claim.send);
            })
            .await
        }
    });

    tokio::time::sleep(Duration::from_millis(1)).await;
    request.abort();

    let sent = tokio::time::timeout(Duration::from_secs(5), launched.recv()).await;

    assert!(matches!(sent, Ok(Some(true))), "the claim was stranded");
}

#[tokio::test]
async fn clicks_just_before_a_timer_second_never_cost_the_timer_its_run() {
    let (_dir, store, id) = task_in_a_rig().await;
    let next: i64 = store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT next_due_at FROM schedule_tasks WHERE task_id = ?1",
                [id.to_string()],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();
    let timer = store
        .write(move |tx| {
            claim_manual(tx, id, next - 1, Uuid::now_v7())?;
            claim_manual(tx, id, next - 1, Uuid::now_v7())?;

            claim_timer(tx, id, next, next)
        })
        .await
        .unwrap();

    assert!(timer.is_some(), "the scheduled run was lost to a click");
}

#[tokio::test]
async fn a_stranded_unconfirmed_run_is_resent_by_run_now_and_the_timer() {
    let (_dir, store, id) = task_in_a_rig().await;
    let first = store
        .write(move |tx| {
            let claim = claim_manual(tx, id, NOW, Uuid::now_v7())?;

            crate::schedule::pending::mark_unconfirmed(tx, claim.run.run_id)?;

            Ok(claim)
        })
        .await
        .unwrap();
    let next: i64 = store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT next_due_at FROM schedule_tasks WHERE task_id = ?1",
                [id.to_string()],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();
    let (click, timer) = store
        .write(move |tx| {
            let click = claim_manual(tx, id, NOW + 5, Uuid::now_v7())?;
            let timer = claim_timer(tx, id, next, next)?;

            Ok((click, timer))
        })
        .await
        .unwrap();
    let timer = timer.expect("the timer claimed nothing");
    let runs: i64 = store
        .read(move |conn| {
            Ok(conn.query_row("SELECT COUNT(*) FROM schedule_runs", [], |row| row.get(0))?)
        })
        .await
        .unwrap();

    assert!(click.send && timer.send, "the stranded run was not resent");
    assert_eq!(click.run.run_id, first.run.run_id);
    assert_eq!(timer.run.run_id, first.run.run_id);
    assert_eq!(click.run.operation, first.run.operation);
    assert_eq!(runs, 1);
}
