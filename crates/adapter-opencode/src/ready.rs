use std::time::Duration;

use markhor_contract::agent_version::{AgentVersion, upgrade_message};
use serde_json::Value;
use tokio::time::{Instant, sleep};

use crate::server::Live;

const INFO_PATH: &str = "/api/info";
const HEALTH_POLL: Duration = Duration::from_millis(150);
const HEALTH_PROBE: Duration = Duration::from_secs(2);
/* the /api wire Markhor speaks */
pub const MINIMUM: AgentVersion = AgentVersion::new(2, 0, 0);
pub const UPGRADE: &str = "run `opencode upgrade`";

pub async fn wait_ready(live: &Live, limit: Duration) -> Result<(), String> {
    let deadline = Instant::now() + limit;
    let mut no_info = false;

    loop {
        if live.is_gone() {
            return Err("opencode serve exited during startup".to_owned());
        }

        let probe = HEALTH_PROBE.min(deadline.saturating_duration_since(Instant::now()));
        let reply = live
            .endpoint
            .call("GET", INFO_PATH, None, None, probe)
            .await;

        match reply {
            Ok(reply) if matches!(reply.status, 401 | 403) => {
                return Err("opencode rejected the server password".to_owned());
            }
            Ok(reply) if reply.is_success() => {
                if let Some(version) = reported_version(&reply.json()) {
                    return supported(&version);
                }
            }
            Ok(reply) => no_info = reply.status == 404,
            Err(_) => {}
        }

        if Instant::now() >= deadline {
            return Err(not_ready(limit, no_info));
        }

        sleep(HEALTH_POLL).await;
    }
}

fn supported(version: &str) -> Result<(), String> {
    match upgrade_message("OpenCode", version, MINIMUM, UPGRADE) {
        Some(upgrade) => Err(upgrade),
        None => Ok(()),
    }
}

/* 1.x servers have no /api/info */
fn not_ready(limit: Duration, no_info: bool) -> String {
    if no_info {
        return format!(
            "opencode serve has no {INFO_PATH}; Markhor needs OpenCode {MINIMUM} or newer ({UPGRADE})"
        );
    }

    format!("opencode serve did not become ready within {limit:?}")
}

fn reported_version(info: &Result<Value, String>) -> Option<String> {
    let info = info.as_ref().ok()?;

    ["/version", "/data/version"]
        .iter()
        .filter_map(|pointer| info.pointer(pointer).and_then(Value::as_str))
        .find(|version| !version.trim().is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_known_old_server_is_refused() {
        assert!(supported("2.1.4").is_ok());
        assert!(supported("v2.0.0").is_ok());
        assert!(supported("local-dev").is_ok(), "unknown versions proceed");
        assert!(supported("1.14.19").is_err());
    }
}
