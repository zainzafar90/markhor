use markhor_contract::command::{CommandKind, CommandStatus};
use markhor_contract::ids::{CommandId, ScheduleTaskId};
use markhor_contract::schedule_task::ScheduleCreator;
use rusqlite::Connection;
use uuid::Uuid;

use crate::command::status::set_status;
use crate::command::submit::accept;
use crate::command::text::text_command;
use crate::run::steer::mark_delivered;
use crate::schedule::claim::claim_manual;
use crate::schedule::guards::{Skip, check_guards};
use crate::schedule::ops::create_task;
use crate::schedule::settle::mark_queued;
use crate::schedule::task_row::find_task;
use crate::schedule::test_rig::{NOW, body, rig};
use crate::store::handle::Store;

pub(super) async fn queued_run(
    enabled: bool,
) -> (tempfile::TempDir, Store, ScheduleTaskId, CommandId) {
    let (dir, store, adapters, chat) = rig().await;
    let (view, _) = create_task(
        &store,
        adapters.clone(),
        body(chat, enabled),
        ScheduleCreator::Person,
        NOW,
    )
    .await
    .unwrap();
    let (task, command) = (view.task_id, CommandId::new_v7());
    let meta = store.meta();

    store
        .write(move |tx| {
            let claim = claim_manual(tx, task, NOW, Uuid::now_v7())?;
            let text = text_command(command, CommandKind::QueueNext, "go".to_owned());

            accept(tx, meta, &adapters, chat, &text)?;
            mark_queued(tx, claim.run.run_id, command, chat)
        })
        .await
        .unwrap();

    (dir, store, task, command)
}

fn run_state(conn: &Connection, command: CommandId) -> rusqlite::Result<String> {
    conn.query_row(
        "SELECT state FROM schedule_runs WHERE command_id = ?1",
        [command.to_string()],
        |row| row.get(0),
    )
}

#[tokio::test]
async fn an_unknown_delivery_keeps_the_run_open_so_the_next_occurrence_waits() {
    let (_dir, store, task_id, command) = queued_run(false).await;

    let (state, skip) = store
        .write(move |tx| {
            set_status(tx, command, CommandStatus::DispatchUnknown)?;

            let task = find_task(tx, task_id)?.unwrap();

            Ok((run_state(tx, command)?, check_guards(tx, &task, NOW + 900)?))
        })
        .await
        .unwrap();

    assert!(state == "queued" || state == "running", "run was {state}");
    assert_eq!(skip, Some(Skip::StillRunning));
}

#[tokio::test]
async fn resolving_an_unknown_delivery_settles_the_run() {
    let (_dir, store, _, command) = queued_run(false).await;

    let state = store
        .write(move |tx| {
            set_status(tx, command, CommandStatus::DispatchUnknown)?;
            set_status(tx, command, CommandStatus::Completed)?;

            Ok(run_state(tx, command)?)
        })
        .await
        .unwrap();

    assert_eq!(state, "done");
}

#[tokio::test]
async fn a_promoted_message_the_agent_takes_settles_its_schedule_run() {
    let (_dir, store, _, command) = queued_run(false).await;

    let state = store
        .write(move |tx| {
            tx.execute(
                "UPDATE command_states SET status = 'steering' WHERE command_id = ?1",
                [command.to_string()],
            )?;
            assert!(mark_delivered(tx, command)?);

            Ok(run_state(tx, command)?)
        })
        .await
        .unwrap();

    assert_eq!(state, "done");
}
