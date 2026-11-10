/* ported from T3 Code (MIT): packages/provider-acp-registry/src/server/driver.ts */
use std::sync::Arc;

use markhor_contract::acp_agent::{AcpAgentId, AcpAgentInfo};
use markhor_contract::harness::Harness;

use crate::chat::chat_live_settings::view;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::AcpAgentOption;
use crate::ffi::ffi_records_settings::ModelsView;
use crate::newchat::newchat_create::NewChat;
use crate::session::session_core::Session;
use crate::wire::wire_api_chat as chat_api;

pub(crate) fn agent_id(text: &str) -> Result<AcpAgentId, CoreError> {
    AcpAgentId::parse(text).map_err(|_| CoreError::invalid("that agent name is not valid"))
}

/* none unless the server runs the acp harness */
pub fn acp_agent_options(harnesses: &[Harness], agents: &[AcpAgentInfo]) -> Vec<AcpAgentOption> {
    if !harnesses.contains(&Harness::Acp) {
        return Vec::new();
    }

    agents
        .iter()
        .map(|agent| AcpAgentOption {
            id: agent.id.to_string(),
            label: agent.label.clone(),
        })
        .collect()
}

impl NewChat {
    /* a chat on one ACP agent */
    pub fn parse_acp(
        project: Option<String>,
        acp_agent: &str,
        text: String,
        attachments: Vec<String>,
    ) -> Result<Self, CoreError> {
        let id = agent_id(acp_agent)?;
        let native = Self::parse(project, AgentKind::Claude, text, attachments)?;

        Ok(Self {
            harness: Harness::Acp,
            acp_agent: Some(id),
            ..native
        })
    }
}

impl Session {
    pub fn acp_agent_options(&self) -> Vec<AcpAgentOption> {
        let state = self.lock();

        acp_agent_options(&state.harnesses, &state.acp_agents)
    }

    /* never cached; the cache is per harness */
    pub async fn new_chat_acp_models(
        self: &Arc<Self>,
        acp_agent: String,
    ) -> Result<ModelsView, CoreError> {
        let id = agent_id(&acp_agent)?;
        let transport = self.transport()?;
        let reply = self.guard(&transport, chat_api::acp_models(&transport, &id).await)?;

        Ok(view(AgentKind::Acp, &reply))
    }
}

#[cfg(test)]
#[path = "newchat-acp-tests.rs"]
mod tests;
