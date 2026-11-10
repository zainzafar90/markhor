use markhor_contract::handoff::SwitchAgentRequest;
use rusqlite::Connection;

use crate::account::store::require_active;
use crate::adapter_select::Adapters;
use crate::conversation::acp::acp_choice;
use crate::conversation::controls::valid_effort;
use crate::conversation::settings::valid_model_name;
use crate::handoff::key::AgentKey;
use crate::handoff::plan::Pick;
use crate::op_error::OpError;
use markhor_contract::reply::ErrorCode;

/* account must be live and belong to agent */
fn require_account(conn: &Connection, request: &SwitchAgentRequest) -> Result<(), OpError> {
    let Some(id) = request.account else {
        return Ok(());
    };
    let row = require_active(conn, id)?;

    if row.harness != request.harness {
        return Err(OpError::invalid(format!(
            "{} is an account of {}, not {}",
            row.label,
            row.harness.as_str(),
            request.harness.as_str()
        )));
    }

    Ok(())
}

pub fn validated(
    conn: &Connection,
    request: &SwitchAgentRequest,
    adapters: &Adapters,
) -> Result<Pick, OpError> {
    if adapters.get(request.harness).is_none() {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            format!("{} is not enabled on this server", request.harness.as_str()),
        ));
    }

    let acp = acp_choice(request.harness, request.acp_agent.as_ref(), adapters)?;

    require_account(conn, request)?;

    Ok(Pick {
        target: AgentKey {
            harness: request.harness,
            acp_agent: acp,
            account: request.account,
        },
        model: request.model.as_deref().map(valid_model_name).transpose()?,
        effort: request.effort.as_deref().map(valid_effort).transpose()?,
        fresh: request.fresh,
    })
}
