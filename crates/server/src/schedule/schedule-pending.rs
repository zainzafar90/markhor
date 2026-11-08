use std::sync::Arc;

use crate::schedule::send::send_claimed;
use crate::schedule::settle::{fail_pending, sync_open_runs};
use crate::server_app::App;
use markhor_contract::ids::ScheduleRunId;
use rusqlite::{Connection, params};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;
use crate::schedule::claim::Claim;
use crate::schedule::run_row::run_by_id;
use crate::schedule::task_row::find_task;

pub const FOLDER_BUSY: &str = "folder busy; retrying";

pub const SEND_UNCONFIRMED: &str = "send not confirmed; retrying";

pub fn mark_folder_busy(conn: &Connection, run: ScheduleRunId) -> Result<(), OpError> {
    mark_pending(conn, run, FOLDER_BUSY)
}

pub fn mark_unconfirmed(conn: &Connection, run: ScheduleRunId) -> Result<(), OpError> {
    mark_pending(conn, run, SEND_UNCONFIRMED)
}

fn mark_pending(conn: &Connection, run: ScheduleRunId, reason: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE schedule_runs SET reason = ?2 WHERE run_id = ?1 AND state = 'pending'",
        params![run.to_string(), reason],
    )?;

    Ok(())
}

pub fn retry_pending(conn: &Connection) -> Result<Vec<Claim>, OpError> {
    let mut query = conn.prepare(
        "SELECT run_id FROM schedule_runs WHERE state = 'pending' AND reason IN (?1, ?2)",
    )?;
    let ids = query
        .query_map([FOLDER_BUSY, SEND_UNCONFIRMED], |row| {
            row.get::<_, String>(0)
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut claims = Vec::new();

    for id in ids {
        let run = run_by_id(conn, parse_uuid(&id)?)?
            .ok_or_else(|| OpError::not_found("pending run disappeared"))?;
        let task = find_task(conn, run.task_id)?
            .ok_or_else(|| OpError::not_found("pending task disappeared"))?;

        claims.push(Claim {
            task,
            run,
            send: true,
            replayed: false,
            notice: None,
        });
    }

    Ok(claims)
}

pub async fn recover(app: &Arc<App>) -> Result<(), OpError> {
    let (failed, settled, retries) = app
        .store
        .write(|tx| {
            Ok((
                fail_pending(tx, "server restarted")?,
                sync_open_runs(tx)?,
                crate::schedule::pending::retry_pending(tx)?,
            ))
        })
        .await?;

    for claim in retries {
        tokio::spawn(send_claimed(app.clone(), claim));
    }

    if failed + settled > 0 {
        tracing::info!(failed, settled, "settled scheduled runs at boot");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::test_rig::{NOW, body, rig};

    #[tokio::test]
    async fn an_unconfirmed_send_survives_restart_as_the_same_pending_send() {
        let (_dir, store, adapters, chat) = rig().await;
        let request = body(chat, true);
        let task = request.task_id;

        crate::schedule::ops::create_task(
            &store,
            adapters,
            request,
            markhor_contract::schedule_task::ScheduleCreator::Person,
            NOW,
        )
        .await
        .unwrap();
        let retries = store
            .write(move |tx| {
                let claim =
                    crate::schedule::claim::claim_manual(tx, task, NOW, uuid::Uuid::now_v7())?;

                mark_unconfirmed(tx, claim.run.run_id)?;
                crate::schedule::settle::fail_pending(tx, "server restarted")?;

                retry_pending(tx)
            })
            .await
            .unwrap();

        assert_eq!(retries.len(), 1);
    }

    #[tokio::test]
    async fn folder_contention_survives_restart_as_the_same_pending_send() {
        let (_dir, store, adapters, chat) = rig().await;
        let request = body(chat, true);
        let task = request.task_id;

        crate::schedule::ops::create_task(
            &store,
            adapters,
            request,
            markhor_contract::schedule_task::ScheduleCreator::Person,
            NOW,
        )
        .await
        .unwrap();
        let run = store
            .write(move |tx| {
                let claim =
                    crate::schedule::claim::claim_manual(tx, task, NOW, uuid::Uuid::now_v7())?;

                mark_folder_busy(tx, claim.run.run_id)?;

                Ok(claim.run.run_id)
            })
            .await
            .unwrap();
        let retries = store
            .write(|tx| {
                crate::schedule::settle::fail_pending(tx, "server restarted")?;

                retry_pending(tx)
            })
            .await
            .unwrap();

        assert_eq!(retries.len(), 1);
        assert_eq!(retries[0].run.run_id, run);
        assert_eq!(
            retries[0].run.state,
            markhor_contract::schedule_run::ScheduleRunState::Pending
        );
        assert_eq!(retries[0].run.ended_at, None);
    }
}
