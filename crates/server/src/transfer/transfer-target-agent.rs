use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::agent_cli::AgentCliStatus;
use markhor_contract::harness::Harness;
use markhor_contract::transfer::{Refusal, RefusalReason};

use crate::adapter_select::Adapters;
use crate::agent_cli::spec::spec_of;
use crate::conversation::acp::acp_choice;
use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::target_plan::refusal;

/* an ACP chat needs its own agent here, not just any ACP agent */
pub fn agent_available(
    adapters: &Adapters,
    harness: Harness,
    acp_agent: Option<&AcpAgentId>,
) -> bool {
    adapters.get(harness).is_some() && acp_choice(harness, acp_agent, adapters).is_ok()
}

/* an agent without a managed CLI has nothing to probe */
pub async fn agent_status(app: &App, harness: Harness) -> Result<Option<AgentCliStatus>, OpError> {
    if spec_of(harness).is_none() {
        return Ok(None);
    }

    let views = app.agent_cli.list(false).await?;

    Ok(views
        .into_iter()
        .find(|view| view.harness == harness)
        .map(|view| view.status))
}

pub fn agent_refusal(enabled: bool, status: Option<AgentCliStatus>) -> Option<Refusal> {
    let (reason, message) = match (enabled, status) {
        (false, _) => (RefusalReason::AgentOff, "The agent is not enabled there"),
        (_, Some(AgentCliStatus::SignedOut)) => (
            RefusalReason::AgentSignedOut,
            "The agent is signed out there",
        ),
        (_, Some(AgentCliStatus::TooOld)) => {
            (RefusalReason::AgentTooOld, "The agent is too old there")
        }
        (_, Some(AgentCliStatus::NotInstalled)) => (
            RefusalReason::AgentMissing,
            "The agent is not installed there",
        ),
        _ => return None,
    };

    Some(refusal(reason, message))
}

#[cfg(test)]
#[path = "transfer-target-agent-tests.rs"]
mod tests;
