/* ported from T3 Code (MIT): packages/provider-acp/src/server/AcpSessionRuntime.ts */
use std::time::Duration;

use serde_json::{Value, json};
use tokio::time::{Instant, timeout_at};

use crate::acp_call::{CallError, settle};
use crate::acp_io::Conn;

const REPLAY_IDLE_GAP: Duration = Duration::from_secs(2);

/* quiet after replay means loaded; else await reply */
pub async fn await_load(
    conn: &mut Conn,
    id: u64,
    session: &str,
    within: Duration,
    idle: &Value,
) -> Result<Value, CallError> {
    let deadline = Instant::now() + within;
    let mut last_replay: Option<Instant> = None;

    loop {
        let quiet_at = last_replay.map(|at| at + REPLAY_IDLE_GAP);
        let wake = quiet_at.map_or(deadline, |at| at.min(deadline));
        let mut aside = |method: &str, params: &Value| {
            if method == "session/update" && params["sessionId"] == json!(session) {
                last_replay = Some(Instant::now());
            }
        };

        match timeout_at(wake, conn.recv()).await {
            Ok(received) => {
                if let Some(done) = settle(conn, id, received, &mut aside) {
                    return done;
                }
            }
            Err(_) if quiet_at.is_some_and(|at| at <= deadline) => return Ok(idle.clone()),
            Err(_) => return Err(CallError::TimedOut),
        }
    }
}
