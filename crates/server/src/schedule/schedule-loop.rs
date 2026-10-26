use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use zenro_contract::ids::ScheduleTaskId;

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;
use crate::schedule::claim::{Claim, claim_timer};
use crate::schedule::notice::send_notice;
use crate::schedule::send::send_claimed;
use crate::schedule::settle::{fail_pending, sync_open_runs};
use crate::server_app::App;

/* wall-clock checks catch a sleeping Mac */
const MAX_SLEEP_SECONDS: i64 = 60;
const BATCH: u32 = 20;
const RETRY_PAUSE: Duration = Duration::from_secs(5);

/* whole seconds ahead, trimmed to land just after the second turns */
fn until_boundary(seconds: u64) -> Result<Duration, OpError> {
    if seconds == 0 {
        return Ok(Duration::ZERO);
    }

    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| OpError::Persistence("system clock is before 1970".to_owned()))?;
    let into_second = u64::from(since_epoch.subsec_millis());

    Ok(Duration::from_millis(seconds * 1_000 - into_second + 2))
}

enum Wait {
    /* nothing enabled: only a change wakes the loop */
    Idle,
    Until(Duration),
}

fn clock_now(app: &App) -> Result<i64, OpError> {
    app.barriers
        .clock()
        .now_unix()
        .map_err(OpError::Persistence)
}

fn due_tasks(conn: &Connection, now: i64) -> Result<Vec<(ScheduleTaskId, i64)>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT task_id, next_due_at FROM schedule_tasks
         WHERE enabled = 1 AND next_due_at <= ?1 ORDER BY next_due_at LIMIT ?2",
    )?;
    let rows = statement.query_map(rusqlite::params![now, BATCH], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    let mut due = Vec::new();

    for row in rows {
        let (id, next) = row?;

        due.push((ScheduleTaskId(parse_uuid(&id)?), next));
    }

    Ok(due)
}

fn next_wakeup(conn: &Connection) -> Result<Option<i64>, OpError> {
    Ok(conn.query_row(
        "SELECT MIN(next_due_at) FROM schedule_tasks WHERE enabled = 1",
        [],
        |row| row.get(0),
    )?)
}

pub fn launch(app: &Arc<App>, claim: Claim) {
    if let Some(body) = claim.notice.clone() {
        let (app, claim) = (app.clone(), claim.clone());

        tokio::spawn(async move { send_notice(&app, &claim, &body).await });
    }

    if claim.send {
        tokio::spawn(send_claimed(app.clone(), claim));
    }
}

async fn tick(app: &Arc<App>) -> Result<Wait, OpError> {
    let now = clock_now(app)?;
    let (due, idle_next) = app
        .store
        .read(move |conn| Ok((due_tasks(conn, now)?, next_wakeup(conn)?)))
        .await?;
    let fired = !due.is_empty();

    let mut broken = false;

    for (task_id, expected) in due {
        let claimed = app
            .store
            .write(move |tx| claim_timer(tx, task_id, expected, now))
            .await;

        match claimed {
            Ok(Some(claim)) => launch(app, claim),
            Ok(None) => {}
            Err(error) => {
                tracing::error!(%task_id, %error, "cannot claim a due scheduled task");
                broken = true;
            }
        }
    }

    /* a broken task must not spin the loop */
    if broken {
        return Ok(Wait::Until(RETRY_PAUSE));
    }

    /* a claim moves next_due_at, so only a pass that fired rereads */
    let next = match fired {
        true => app.store.read(|conn| next_wakeup(conn)).await?,
        false => idle_next,
    };

    Ok(match next {
        None => Wait::Idle,
        Some(next) => {
            let seconds = (next - clock_now(app)?).clamp(0, MAX_SLEEP_SECONDS);

            Wait::Until(until_boundary(seconds.unsigned_abs())?)
        }
    })
}

/* at boot every pending run is stale */
async fn recover(app: &Arc<App>) -> Result<(), OpError> {
    let (failed, settled) = app
        .store
        .write(|tx| Ok((fail_pending(tx, "server restarted")?, sync_open_runs(tx)?)))
        .await?;

    if failed + settled > 0 {
        tracing::info!(failed, settled, "settled scheduled runs at boot");
    }

    Ok(())
}

pub async fn run_schedule_loop(app: Arc<App>) {
    let mut shutdown = app.shutdown.clone();
    let started = Instant::now();

    if let Err(error) = recover(&app).await {
        tracing::error!(%error, "cannot settle scheduled runs at boot");
    }

    let mut booted = false;

    loop {
        if *shutdown.borrow() {
            return;
        }

        let wait = match tick(&app).await {
            Ok(wait) => wait,
            Err(error) => {
                tracing::error!(%error, "schedule pass failed; retrying");

                Wait::Until(RETRY_PAUSE)
            }
        };
        if !booted {
            booted = true;
            tracing::debug!(
                elapsed_ms = started.elapsed().as_millis(),
                "schedule boot pass done"
            );
        }

        let timer = async {
            match wait {
                Wait::Idle => std::future::pending::<()>().await,
                Wait::Until(pause) => tokio::time::sleep(pause).await,
            }
        };

        tokio::select! {
            _ = shutdown.changed() => return,
            () = app.schedule_wake.notified() => {}
            () = app.barriers.clock().moved() => {}
            () = timer => {}
        }

        tracing::debug!("schedule loop woke");
    }
}
