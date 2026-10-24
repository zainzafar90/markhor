use std::time::Duration;

use serde_json::Value;
use tokio::time::{Instant, sleep};

use crate::server::Live;

const INFO_PATH: &str = "/api/info";
const HEALTH_POLL: Duration = Duration::from_millis(150);
const HEALTH_PROBE: Duration = Duration::from_secs(2);

pub async fn wait_ready(live: &Live, limit: Duration) -> Result<(), String> {
    let deadline = Instant::now() + limit;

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
            Ok(reply) if reply.is_success() && reports_version(&reply.json()) => return Ok(()),
            _ => {}
        }

        if Instant::now() >= deadline {
            return Err(format!(
                "opencode serve did not become ready within {limit:?}"
            ));
        }

        sleep(HEALTH_POLL).await;
    }
}

fn reports_version(info: &Result<Value, String>) -> bool {
    let Ok(info) = info else {
        return false;
    };

    ["/version", "/data/version"]
        .iter()
        .filter_map(|pointer| info.pointer(pointer).and_then(Value::as_str))
        .any(|version| !version.trim().is_empty())
}
