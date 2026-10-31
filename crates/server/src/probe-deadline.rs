use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply};
use tokio::time::timeout;

/* route's hard deadline over any adapter probe */
pub const PROBE_DEADLINE: Duration = Duration::from_secs(5);

/* starts the agent and opens a session first */
pub const ACP_PROBE_DEADLINE: Duration = Duration::from_secs(15);

pub async fn answer_within<T>(reply: ProbeReply<T>, what: &str) -> Result<T, ProbeError> {
    answer_in(PROBE_DEADLINE, reply, what).await
}

/* a timeout reports a failed probe */
pub async fn answer_in<T>(
    limit: Duration,
    reply: ProbeReply<T>,
    what: &str,
) -> Result<T, ProbeError> {
    match timeout(limit, reply).await {
        Ok(Ok(answer)) => answer,
        Ok(Err(_)) => Err(ProbeError::Failed(format!("{what} dropped its reply"))),
        Err(_) => Err(ProbeError::Failed(format!(
            "{what} timed out after {}s",
            limit.as_secs()
        ))),
    }
}
