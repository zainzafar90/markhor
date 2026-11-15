use std::sync::Arc;

use markhor_contract::agent_mcp::{ProjectAgentTools, ProjectAgentToolsReply};
use markhor_contract::ids::ProjectId;

use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_api_settings as settings;

/* every save sends all switches */
pub fn with_own_mcp(current: ProjectAgentToolsReply, on: bool) -> ProjectAgentTools {
    ProjectAgentTools {
        enabled: current.enabled,
        show: current.show,
        own_mcp: on,
    }
}

impl Session {
    fn project_of(&self, chat: &str) -> Result<ProjectId, CoreError> {
        let id = conversation_id(chat)?;
        let state = self.lock();
        let found = state.chats.iter().find(|each| each.conversation_id == id);

        found
            .and_then(|each| each.project_id)
            .ok_or_else(|| CoreError::invalid("this chat has no project"))
    }

    pub async fn own_mcp(
        self: &Arc<Self>,
        chat: &str,
        ticket: Option<&str>,
    ) -> Result<bool, CoreError> {
        if self.demo {
            return Ok(self.lock().demo_shared.own_mcp);
        }

        let project = self.project_of(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self.guard(&transport, settings::agent_tools(&transport, project).await)?;

        Ok(reply.own_mcp)
    }

    pub async fn set_own_mcp(
        self: &Arc<Self>,
        chat: &str,
        on: bool,
        ticket: Option<&str>,
    ) -> Result<bool, CoreError> {
        if self.demo {
            self.lock().demo_shared.own_mcp = on;

            return Ok(on);
        }

        let project = self.project_of(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let current = self.guard(&transport, settings::agent_tools(&transport, project).await)?;
        let body = with_own_mcp(current, on);
        let reply = self.guard(
            &transport,
            settings::set_agent_tools(&transport, project, &body).await,
        )?;

        Ok(reply.own_mcp)
    }
}
