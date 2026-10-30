use markhor_contract::ids::CommandId;
use markhor_contract::schedule_task::ScheduleCreator;
use rusqlite::params;
use uuid::Uuid;

use crate::schedule::claim::claim_manual;
use crate::schedule::notice::task_title;
use crate::schedule::ops::create_task;
use crate::schedule::run_row::prune_runs;
use crate::schedule::test_rig::{NOW, body, rig};

#[tokio::test]
async fn a_run_commands_task_names_its_push_and_an_unknown_command_names_nothing() {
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
    let command = CommandId::new_v7();

    store
        .write(move |tx| {
            let claim = claim_manual(tx, id, NOW, Uuid::now_v7())?;

            tx.execute(
                "UPDATE schedule_runs SET command_id = ?2 WHERE run_id = ?1",
                params![claim.run.run_id.to_string(), command.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let named = store
        .read(move |c| task_title(c, Some(command)))
        .await
        .unwrap();
    let other = store
        .read(|c| task_title(c, Some(CommandId::new_v7())))
        .await
        .unwrap();

    assert_eq!(named.as_deref(), Some("Nightly"));
    assert_eq!(other, None);
}

#[tokio::test]
async fn history_keeps_the_newest_thousand_ended_runs_and_every_open_one() {
    let (_dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters,
        body(chat, false),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let id = view.task_id;

    store
        .write(move |tx| {
            for due in 1..=1005_i64 {
                tx.execute(
                    "INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at, ended_at)
                     VALUES (hex(randomblob(8)), ?1, ?2, 'skipped', ?2, ?2)",
                    params![id.to_string(), due],
                )?;
            }

            tx.execute(
                "INSERT INTO schedule_runs (run_id, task_id, due_at, state, created_at)
                 VALUES ('open', ?1, 0, 'pending', 0)",
                [id.to_string()],
            )?;
            prune_runs(tx, id, NOW)?;

            Ok(())
        })
        .await
        .unwrap();

    let (total, open): (i64, i64) = store
        .read(|c| {
            Ok(c.query_row(
                "SELECT COUNT(*), SUM(state = 'pending') FROM schedule_runs",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .await
        .unwrap();

    assert_eq!((total, open), (1001, 1));
}
