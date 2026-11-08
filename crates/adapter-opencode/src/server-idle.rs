use std::sync::{Arc, Weak};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::watch;
use tokio::time::sleep;

use crate::http::Endpoint;
use crate::interrupt::became_true;
use crate::server_lease::{Current, Usage};
use crate::session_api::success_json;

const ACTIVITY_LIMIT: Duration = Duration::from_secs(10);
const ACTIVE_PATH: &str = "/api/session/active";

/* dropping the process stops the server */
pub async fn stop_when_idle(
    slot: Weak<Current>,
    usage: Arc<Usage>,
    idle: Duration,
    mut exited: watch::Receiver<bool>,
) {
    loop {
        let waited = usage.idle_for().unwrap_or_default();

        tokio::select! {
            _ = sleep(idle.saturating_sub(waited)) => {}
            _ = usage.ended.notified() => {
                if learn_quiet(&slot, &usage).await.is_none() {
                    return;
                }

                continue;
            }
            /* replaced or exited: nothing left to stop */
            _ = became_true(&mut exited) => return,
        }

        if usage.idle_for().is_none_or(|waited| waited < idle) {
            continue;
        }

        match learn_quiet(&slot, &usage).await {
            None => return,
            Some(false) => {
                tracing::info!("opencode server may have native work; keeping it");
                usage.touch();
            }
            Some(true) if stop_if_idle(&slot, &usage, idle) => return,
            Some(true) => {}
        }
    }
}

/* None: the slot holds another server */
fn our_endpoint(slot: &Weak<Current>, usage: &Arc<Usage>) -> Option<Option<Endpoint>> {
    let slot = slot.upgrade()?;
    let current = slot.lock().ok()?;
    let process = current
        .as_ref()
        .filter(|process| Arc::ptr_eq(&process.usage, usage))?;

    let endpoint = match &*process.ready.borrow() {
        Some(Ok(live)) => Some(live.endpoint.clone()),
        _ => None,
    };

    Some(endpoint)
}

async fn learn_quiet(slot: &Weak<Current>, usage: &Arc<Usage>) -> Option<bool> {
    let epoch = usage.epoch();

    let quiet = match our_endpoint(slot, usage)? {
        /* never ready, so nothing runs there */
        None => true,
        Some(endpoint) => match native_busy(&endpoint, &usage.directories()).await {
            Ok(busy) => !busy,
            Err(error) => {
                tracing::warn!(%error, "could not check opencode activity; keeping its server");

                false
            }
        },
    };

    usage.learned(epoch, quiet);

    Some(usage.quiet())
}

fn stop_if_idle(slot: &Weak<Current>, usage: &Arc<Usage>, idle: Duration) -> bool {
    let Some(slot) = slot.upgrade() else {
        return true;
    };
    let Ok(mut current) = slot.lock() else {
        return true;
    };
    let ours = current
        .as_ref()
        .is_some_and(|process| Arc::ptr_eq(&process.usage, usage));

    if !ours {
        return true;
    }

    let idle_enough = usage.idle_for().is_some_and(|waited| waited >= idle);

    if !idle_enough || !usage.quiet() {
        return false;
    }

    tracing::info!(?idle, "stopping the idle opencode server");
    *current = None;

    true
}

/* any listed session not idle is native work */
async fn native_busy(endpoint: &Endpoint, directories: &[String]) -> Result<bool, String> {
    for directory in directories {
        let reply = endpoint
            .call("GET", ACTIVE_PATH, Some(directory), None, ACTIVITY_LIMIT)
            .await
            .map_err(|error| format!("activity check failed: {error}"))?;

        /* no activity list, so no native work to see */
        if reply.status == 404 {
            continue;
        }

        if listed_busy(&success_json(&reply, "activity check")?)? {
            return Ok(true);
        }
    }

    Ok(false)
}

fn listed_busy(value: &Value) -> Result<bool, String> {
    let sessions = value
        .get("data")
        .unwrap_or(value)
        .as_object()
        .ok_or("OpenCode activity is not a session map")?;

    Ok(sessions
        .values()
        .any(|state| state.get("type").and_then(Value::as_str) != Some("idle")))
}

#[cfg(test)]
#[path = "server-idle-tests.rs"]
mod tests;
