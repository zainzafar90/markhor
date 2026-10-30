use std::process::Stdio;
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};

use crate::process::group_run::group_command;
use crate::process::stop::end_group;

const TERM_GRACE: Duration = Duration::from_secs(3);
const REAP_LIMIT: Duration = Duration::from_secs(2);

/* the watchdog leads; native exec keeps rejection distinguishable */
async fn watcher(deadline: Instant) -> Result<Child, String> {
    let mut child = group_command("/bin/sh")
        .arg("-c")
        .arg(include_str!("agent-cli-watch.sh"))
        .arg("markhor-watch")
        .arg(TERM_GRACE.as_secs().to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(false)
        .spawn()
        .map_err(|error| format!("cannot start the updater watchdog: {error}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "updater watchdog has no readiness pipe".to_owned())?;
    let mut ready = [0];

    tokio::time::timeout_at(deadline.into(), stdout.read_exact(&mut ready))
        .await
        .map_err(|_| "updater watchdog did not become ready in time".to_owned())?
        .map_err(|error| format!("cannot read updater watchdog readiness: {error}"))?;

    if ready != *b"." {
        return Err("updater watchdog readiness was invalid".to_owned());
    }

    Ok(child)
}

pub async fn spawn(
    command: &mut Command,
    watched: bool,
    deadline: Instant,
    on_start: impl AsyncFnOnce(u32) -> Result<(), String>,
) -> Result<(Child, Option<Child>), String> {
    let mut watchdog = if watched {
        Some(watcher(deadline).await?)
    } else {
        None
    };
    let group = watchdog.as_ref().and_then(Child::id);
    let started = async {
        if let Some(group) = group {
            on_start(group).await?;
            command.process_group(i32::try_from(group).map_err(|error| error.to_string())?);

            return spawn_command(command, deadline).await;
        }

        let mut child = spawn_command(command, deadline).await?;

        if group.is_none()
            && let Some(id) = child.id()
            && let Err(error) = on_start(id).await
        {
            finish(&mut child, None, Some(id)).await?;

            return Err(error);
        }

        Ok(child)
    }
    .await;

    match started {
        Ok(child) => Ok((child, watchdog)),
        Err(error) => {
            if let Some(watchdog) = watchdog.as_mut() {
                stand_down(watchdog).await;
                finish(watchdog, None, group).await?;
            }

            Err(error)
        }
    }
}

async fn spawn_command(command: &mut Command, deadline: Instant) -> Result<Child, String> {
    markhor_contract::executable_spawn::spawn_async(|| command.spawn(), deadline)
        .await
        .map_err(|error| format!("cannot start the command: {error}"))
}

/* done disarms the watchdog before group cleanup */
pub async fn finish(
    child: &mut Child,
    mut watchdog: Option<Child>,
    group: Option<u32>,
) -> Result<(), String> {
    if let Some(watchdog) = watchdog.as_mut() {
        stand_down(watchdog).await;
    }

    end_group(group).await?;
    reap(child).await?;

    if let Some(watchdog) = watchdog.as_mut() {
        reap(watchdog).await?;
    }

    Ok(())
}

async fn stand_down(watchdog: &mut Child) {
    if let Some(mut stdin) = watchdog.stdin.take() {
        let _ = stdin.write_all(b"done\n").await;
    }
}

async fn reap(child: &mut Child) -> Result<(), String> {
    tokio::time::timeout(REAP_LIMIT, child.wait())
        .await
        .map_err(|_| "command could not be reaped in time".to_owned())?
        .map_err(|error| format!("command could not be reaped: {error}"))?;

    Ok(())
}

#[cfg(test)]
#[path = "agent-cli-watch-tests.rs"]
mod tests;
