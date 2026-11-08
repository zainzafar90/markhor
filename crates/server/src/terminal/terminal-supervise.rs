use std::time::Duration;

use markhor_contract::terminal::{EndReason, TerminalEnd};
use tokio::process::Child;
use tokio::sync::watch;
use tokio::time::Instant;

use crate::terminal::end::end_terminal;
use crate::terminal::session::{Running, Session};
use crate::terminal::track::SAMPLE_DELAY;

const CHUNK: usize = 64 * 1024;
const DRAIN_LIMIT: Duration = Duration::from_millis(500);
const REAP_LIMIT: Duration = Duration::from_secs(5);

/* only reader of the pty */
pub async fn supervise(running: Running, mut shutdown: watch::Receiver<bool>) -> TerminalEnd {
    let Running {
        session,
        mut child,
        mut stop,
    } = running;
    let mut buffer = vec![0; CHUNK];
    let mut open = true;
    let mut idle_at = Instant::now() + session.idle_limit;
    let mut sample_at: Option<Instant> = None;
    /* resolves once; a dropped sender never resolves */
    let closing = async move {
        if shutdown.wait_for(|stop| *stop).await.is_err() {
            std::future::pending::<()>().await;
        }
    };

    tokio::pin!(closing);

    let (reason, exit_code) = loop {
        tokio::select! {
            read = session.pty.read(&mut buffer), if open => match read {
                Ok(0) | Err(_) => open = false,
                Ok(count) => {
                    session.shared.publish(&buffer[..count]);
                    sample_at.get_or_insert_with(|| Instant::now() + SAMPLE_DELAY);
                }
            },
            () = tokio::time::sleep_until(sample_at.unwrap_or_else(Instant::now)), if sample_at.is_some() => {
                sample_at = None;
                session.tracked.sample(session.tty()).await;
            }
            status = child.wait() => {
                break (EndReason::Exited, status.ok().and_then(|status| status.code()));
            }
            Ok(()) = stop.changed() => {
                if let Some(reason) = *stop.borrow() {
                    break (reason, None);
                }
            }
            () = &mut closing => break (EndReason::ServerStopped, None),
            () = tokio::time::sleep_until(idle_at) => match idle_wait(&session) {
                None => break (EndReason::Idle, None),
                Some(wait) => idle_at = Instant::now() + wait,
            },
        }
    };

    let code = finish(&session, &mut child, exit_code).await;
    let end = TerminalEnd {
        reason,
        exit_code: code.filter(|_| reason == EndReason::Exited),
    };

    session.shared.finish(end);

    end
}

/* None: unattended past the limit, end it */
fn idle_wait(session: &Session) -> Option<Duration> {
    match session.shared.unattended_for() {
        Some(quiet) if quiet >= session.idle_limit => None,
        Some(quiet) => Some(session.idle_limit - quiet),
        None => Some(session.idle_limit),
    }
}

/* kernel holds an exiting leader while output unread */
async fn finish(session: &Session, child: &mut Child, exit_code: Option<i32>) -> Option<i32> {
    let mut buffer = vec![0; CHUNK];
    let tracked = session.tracked.groups();
    let ending = end_terminal(session.group(), session.tty(), &tracked);
    let mut ended = None;
    let mut settle: Option<Instant> = None;

    tokio::pin!(ending);

    loop {
        tokio::select! {
            read = session.pty.read(&mut buffer) => match read {
                Ok(0) | Err(_) => break,
                Ok(count) => session.shared.publish(&buffer[..count]),
            },
            result = &mut ending, if ended.is_none() => {
                ended = Some(result);
                settle = Some(Instant::now() + DRAIN_LIMIT);
            }
            () = tokio::time::sleep_until(settle.unwrap_or_else(Instant::now)), if settle.is_some() => break,
        }
    }

    let ended = match ended {
        Some(result) => result,
        None => ending.await,
    };

    let ended_ok = ended.is_ok();

    if let Err(error) = ended {
        tracing::error!(terminal_id = %session.id, %error, "terminal group not confirmed ended");
    }

    if ended_ok {
        session.pty.mark_ended();
    }

    match tokio::time::timeout(REAP_LIMIT, child.wait()).await {
        Ok(Ok(status)) => exit_code.or(status.code()),
        Ok(Err(error)) => {
            tracing::error!(terminal_id = %session.id, %error, "terminal shell not reaped");
            exit_code
        }
        Err(_) => {
            tracing::error!(terminal_id = %session.id, "terminal shell not reaped in time");
            exit_code
        }
    }
}
