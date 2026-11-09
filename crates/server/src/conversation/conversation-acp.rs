use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::harness::Harness;

use crate::adapter_select::Adapters;
use crate::op_error::OpError;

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

pub fn picked_acp_choice(
    harness: Option<Harness>,
    requested: Option<&AcpAgentId>,
    adapters: &Adapters,
) -> Result<Option<AcpAgentId>, OpError> {
    match (harness, requested) {
        (Some(harness), _) => acp_choice(harness, requested, adapters),
        (None, Some(_)) => Err(OpError::invalid(
            "acp_agent needs the acp harness to be chosen",
        )),
        (None, None) => Ok(None),
    }
}

pub fn refuse_bare_acp(harness: Harness, place: &str) -> Result<(), OpError> {
    match harness {
        Harness::Acp => Err(OpError::invalid(format!(
            "an ACP agent cannot be chosen for {place} yet"
        ))),
        _ => Ok(()),
    }
}

pub fn stored_acp_agent(stored: Option<String>) -> Result<Option<AcpAgentId>, OpError> {
    stored
        .map(|text| {
            AcpAgentId::parse(&text)
                .map_err(|error| OpError::Persistence(format!("stored acp agent: {error}")))
        })
        .transpose()
}

#[cfg(test)]
#[path = "conversation-acp-rig.rs"]
pub mod rig;
#[cfg(test)]
#[path = "conversation-acp-tests.rs"]
mod tests;
