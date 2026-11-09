/* ported from T3 Code (MIT): packages/contracts/src/project.ts */
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::harness::Harness;
use markhor_contract::ids::AccountId;
use markhor_contract::project::{Project, ProjectFacts, UpdateProject};
use rusqlite::Connection;

use crate::account::store::find_active;
use crate::adapter_select::Adapters;
use crate::conversation::acp::acp_choice;
use crate::op_error::OpError;
use crate::project::input::enabled_harness;

pub fn touches_defaults(body: &UpdateProject) -> bool {
    body.default_harness.is_some()
        || body.default_acp_agent.is_some()
        || body.default_account_id.is_some()
}

/* agent must exist; acp must be on */
pub fn checked_acp_default(
    adapters: &Adapters,
    change: &Option<Option<AcpAgentId>>,
) -> Result<(), OpError> {
    let Some(Some(agent)) = change else {
        return Ok(());
    };

    enabled_harness(adapters, Harness::Acp)?;
    acp_choice(Harness::Acp, Some(agent), adapters)?;

    Ok(())
}

pub fn apply(
    after: &mut ProjectFacts,
    agent: Option<Option<AcpAgentId>>,
    account: Option<Option<AccountId>>,
) {
    if let Some(agent) = agent {
        after.default_acp_agent = agent;
    }

    if let Some(account) = account {
        after.default_account_id = account;
    }
}

/* the stored defaults must fit the stored harness */
pub fn check_fit(conn: &Connection, facts: &ProjectFacts) -> Result<(), OpError> {
    if facts.default_harness == Harness::Acp && facts.default_acp_agent.is_none() {
        return Err(OpError::invalid(
            "an acp project default needs default_acp_agent",
        ));
    }

    let Some(id) = facts.default_account_id else {
        return Ok(());
    };
    let account = find_active(conn, id)?.ok_or_else(|| OpError::not_found("no such account"))?;

    if account.harness != facts.default_harness {
        return Err(OpError::invalid(
            "that account belongs to a different agent than the project default",
        ));
    }

    Ok(())
}

/* a request that names an agent keeps it */
pub fn chat_acp_agent(
    requested: Option<&AcpAgentId>,
    harness: Harness,
    project: &Project,
) -> Option<AcpAgentId> {
    match (requested, harness) {
        (Some(agent), _) => Some(agent.clone()),
        (None, Harness::Acp) => project.default_acp_agent.clone(),
        (None, _) => None,
    }
}

/* none: Default; removed or other-agent skipped */
pub fn chat_account(
    conn: &Connection,
    project: &Project,
    harness: Harness,
) -> Result<Option<AccountId>, OpError> {
    let Some(id) = project.default_account_id else {
        return Ok(None);
    };

    Ok(find_active(conn, id)?
        .filter(|account| account.harness == harness)
        .map(|account| account.account_id))
}
