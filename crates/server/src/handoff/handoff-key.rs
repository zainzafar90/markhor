use zenro_contract::acp_agent::AcpAgentId;
use zenro_contract::handoff::AgentRef;
use zenro_contract::harness::Harness;

use crate::command::receipt::parse_harness;
use crate::conversation::acp::stored_acp_agent;
use crate::op_error::OpError;
use crate::share::read::agent_label;

/* which agent a native session belongs to */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentKey {
    pub harness: Harness,
    pub acp_agent: Option<AcpAgentId>,
}

impl AgentKey {
    pub fn of(agent: &AgentRef) -> Self {
        Self {
            harness: agent.harness,
            acp_agent: agent.acp_agent.clone(),
        }
    }

    pub fn from_columns(harness: &str, acp_agent: Option<String>) -> Result<Self, OpError> {
        Ok(Self {
            harness: parse_harness(harness)?,
            acp_agent: stored_acp_agent(acp_agent)?,
        })
    }

    /* the primary key part; no agent is the empty string */
    pub fn acp_column(&self) -> String {
        self.acp_agent
            .as_ref()
            .map(|id| id.as_str().to_owned())
            .unwrap_or_default()
    }

    pub fn label(&self) -> String {
        match &self.acp_agent {
            Some(id) => id.as_str().to_owned(),
            None => agent_label(self.harness).to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_acp_agent_is_named_by_its_id_and_a_native_one_by_its_label() {
        let hermes = AgentKey::from_columns("acp", Some("hermes".to_owned())).unwrap();
        let codex = AgentKey::from_columns("codex", None).unwrap();

        assert_eq!(hermes.label(), "hermes");
        assert_eq!(hermes.acp_column(), "hermes");
        assert_eq!(codex.label(), "Codex");
        assert_eq!(codex.acp_column(), "");
    }

    #[test]
    fn two_acp_agents_are_different_agents() {
        let one = AgentKey::from_columns("acp", Some("hermes".to_owned())).unwrap();
        let two = AgentKey::from_columns("acp", Some("gemini-cli".to_owned())).unwrap();

        assert_ne!(one, two);
    }

    #[test]
    fn a_stored_acp_agent_that_is_not_an_id_is_an_error() {
        assert!(AgentKey::from_columns("acp", Some("../x".to_owned())).is_err());
        assert!(AgentKey::from_columns("gpt", None).is_err());
    }
}
