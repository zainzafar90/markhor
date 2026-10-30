use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply};
use tokio::time::timeout;

/* route's hard deadline over any adapter probe */
pub const PROBE_DEADLINE: Duration = Duration::from_secs(5);

/* a timeout reports a failed probe */
pub async fn answer_within<T>(reply: ProbeReply<T>, what: &str) -> Result<T, ProbeError> {
    match timeout(PROBE_DEADLINE, reply).await {
        Ok(Ok(answer)) => answer,
        Ok(Err(_)) => Err(ProbeError::Failed(format!("{what} dropped its reply"))),
        Err(_) => Err(ProbeError::Failed(format!(
            "{what} timed out after {}s",
            PROBE_DEADLINE.as_secs()
        ))),
    }
}
