use markhor_contract::ids::ScriptRunId;
use markhor_contract::project_script::{ProjectScript, ScriptTrigger};

use crate::op_error::OpError;
use crate::process::owned::owned_processes;
use crate::scripts::run_row::{Finish, finish_run, mark_unknown, record_group};
use crate::scripts::store::insert_run;
use crate::scripts::test_store::prepared;

fn leftover_groups(conn: &rusqlite::Connection) -> Result<Vec<(u32, String)>, OpError> {
    Ok(owned_processes(conn)?
        .into_iter()
        .map(|row| (row.process_group, row.start_marker))
        .collect())
}

#[tokio::test]
async fn marking_a_crashed_run_unknown_keeps_unresolved_process_ownership_for_later_boots() {
    let dir = tempfile::tempdir().unwrap();
    let (store, chat) = prepared(dir.path()).await;
    let id = ScriptRunId::new_v7();

    store
        .write(move |tx| {
            insert_run(
                tx,
                id,
                chat,
                &ProjectScript {
                    name: "test".to_owned(),
                    command: "true".to_owned(),
                    timeout_secs: 5,
                },
                ScriptTrigger::Manual,
                "now",
            )?;

            record_group(tx, id, 34567, "original start marker")?;
            mark_unknown(tx)?;

            Ok(())
        })
        .await
        .unwrap();

    let retained = store.read(|conn| leftover_groups(conn)).await.unwrap();

    assert_eq!(retained, [(34567, "original start marker".to_owned())]);
}

#[tokio::test]
async fn uncertain_cleanup_keeps_process_ownership_even_when_the_run_is_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let (store, chat) = prepared(dir.path()).await;
    let id = ScriptRunId::new_v7();

    store
        .write(move |tx| {
            insert_run(
                tx,
                id,
                chat,
                &ProjectScript {
                    name: "test".to_owned(),
                    command: "true".to_owned(),
                    timeout_secs: 5,
                },
                ScriptTrigger::Manual,
                "now",
            )?;

            record_group(tx, id, 34567, "original start marker")?;

            finish_run(
                tx,
                id,
                &Finish {
                    status: markhor_contract::project_script::ScriptRunStatus::Unknown,
                    exit_code: None,
                    output: "cleanup unconfirmed",
                    truncated: false,
                },
            )?;

            Ok(())
        })
        .await
        .unwrap();

    assert_eq!(
        store.read(|conn| leftover_groups(conn)).await.unwrap(),
        [(34567, "original start marker".to_owned())]
    );
}

#[tokio::test]
async fn a_cleanly_finished_run_forgets_its_group_and_a_late_record_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let (store, chat) = prepared(dir.path()).await;
    let id = ScriptRunId::new_v7();

    store
        .write(move |tx| {
            insert_run(
                tx,
                id,
                chat,
                &ProjectScript {
                    name: "test".to_owned(),
                    command: "true".to_owned(),
                    timeout_secs: 5,
                },
                ScriptTrigger::Manual,
                "now",
            )?;

            record_group(tx, id, 34567, "original start marker")?;
            finish_run(
                tx,
                id,
                &Finish {
                    status: markhor_contract::project_script::ScriptRunStatus::Succeeded,
                    exit_code: Some(0),
                    output: "",
                    truncated: false,
                },
            )?;
            record_group(tx, id, 45678, "after the end")?;

            Ok(())
        })
        .await
        .unwrap();

    assert!(
        store
            .read(|conn| leftover_groups(conn))
            .await
            .unwrap()
            .is_empty()
    );
}
