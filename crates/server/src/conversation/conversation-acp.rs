use zenro_contract::acp_agent::AcpAgentId;
use zenro_contract::harness::Harness;

use crate::adapter_select::Adapters;
use crate::op_error::OpError;

/* the rule: an acp chat names a configured agent; no other chat has one */
pub fn acp_choice(
    harness: Harness,
    requested: Option<&AcpAgentId>,
    adapters: &Adapters,
) -> Result<Option<AcpAgentId>, OpError> {
    match (harness, requested) {
        (Harness::Acp, None) => Err(OpError::invalid("an acp chat needs acp_agent")),
        (Harness::Acp, Some(id)) => match adapters.acp_agent(id) {
            Some(_) => Ok(Some(id.clone())),
            None => Err(OpError::invalid(format!(
                "no ACP agent named {id} is configured on this server"
            ))),
        },
        (_, Some(_)) => Err(OpError::invalid(
            "acp_agent only applies to the acp harness",
        )),
        (_, None) => Ok(None),
    }
}

/* places that pick only a harness cannot name an ACP agent yet */
pub fn refuse_bare_acp(harness: Harness, place: &str) -> Result<(), OpError> {
    match harness {
        Harness::Acp => Err(OpError::invalid(format!(
            "an ACP agent cannot be chosen for {place} yet"
        ))),
        _ => Ok(()),
    }
}

/* a stored id was validated on the way in */
pub fn stored_acp_agent(stored: Option<String>) -> Result<Option<AcpAgentId>, OpError> {
    stored
        .map(|text| {
            AcpAgentId::parse(&text)
                .map_err(|error| OpError::Persistence(format!("stored acp agent: {error}")))
        })
        .transpose()
}

#[cfg(test)]
#[path = "conversation-acp-tests.rs"]
mod tests;
