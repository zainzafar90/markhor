use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::handoff::AgentRef;
use markhor_contract::harness::Harness;
use markhor_contract::ids::AccountId;

use crate::account::store::stored_account;
use crate::command::receipt::parse_harness;
use crate::conversation::acp::stored_acp_agent;
use crate::op_error::OpError;
use crate::share::read::agent_label;

/* which agent a native session belongs to */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentKey {
    pub harness: Harness,
    pub acp_agent: Option<AcpAgentId>,
    /* none: the Default account */
    pub account: Option<AccountId>,
}

impl AgentKey {
    pub fn of(agent: &AgentRef) -> Self {
        Self {
            harness: agent.harness,
            acp_agent: agent.acp_agent.clone(),
            account: agent.account,
        }
    }

    pub fn from_columns(
        harness: &str,
        acp_agent: Option<String>,
        account: Option<String>,
    ) -> Result<Self, OpError> {
        Ok(Self {
            harness: parse_harness(harness)?,
            acp_agent: stored_acp_agent(acp_agent)?,
            account: stored_account(account)?,
        })
    }

    /* the primary key part; the Default account is the empty string */
    pub fn account_column(&self) -> String {
        self.account.map(|id| id.to_string()).unwrap_or_default()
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
        let hermes = AgentKey::from_columns("acp", Some("hermes".to_owned()), None).unwrap();
        let codex = AgentKey::from_columns("codex", None, None).unwrap();

        assert_eq!(hermes.label(), "hermes");
        assert_eq!(hermes.acp_column(), "hermes");
        assert_eq!(codex.label(), "Codex");
        assert_eq!(codex.acp_column(), "");
    }

    #[test]
    fn two_acp_agents_are_different_agents() {
        let one = AgentKey::from_columns("acp", Some("hermes".to_owned()), None).unwrap();
        let two = AgentKey::from_columns("acp", Some("gemini-cli".to_owned()), None).unwrap();

        assert_ne!(one, two);
    }

    #[test]
    fn a_stored_acp_agent_that_is_not_an_id_is_an_error() {
        assert!(AgentKey::from_columns("acp", Some("../x".to_owned()), None).is_err());
        assert!(AgentKey::from_columns("gpt", None, None).is_err());
    }

    #[test]
    fn the_same_agent_on_two_accounts_is_two_agents_and_default_is_the_empty_column() {
        let work = "01920000-0000-7000-8000-00000000a001".to_owned();
        let default = AgentKey::from_columns("claude", None, None).unwrap();
        let blank = AgentKey::from_columns("claude", None, Some(String::new())).unwrap();
        let on_work = AgentKey::from_columns("claude", None, Some(work.clone())).unwrap();

        assert_eq!(default, blank);
        assert_ne!(default, on_work);
        assert_eq!(default.account_column(), "");
        assert_eq!(on_work.account_column(), work);
    }

    #[test]
    fn a_stored_account_that_is_not_an_id_is_an_error() {
        assert!(AgentKey::from_columns("claude", None, Some("../x".to_owned())).is_err());
    }
}
