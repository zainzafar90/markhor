use std::sync::Arc;

use markhor_contract::agent_controls::PlanMode;
use markhor_contract::block::BlockKind;
use markhor_contract::handoff::{AgentRef, SwitchAgentReply, SwitchAgentRequest};
use markhor_contract::reply::ErrorCode;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo_settings::{permission_kind, shown_id};
use crate::chat::chat_live_open::adopt_summary;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_settings::{PendingSwitchView, SwitchedAgent};
use crate::inbox::inbox_agent::agent_kind;
use crate::newchat::newchat_acp::agent_id;
use crate::newchat::newchat_options::harness_of;
use crate::wire::wire_api_chat as api;
use crate::wire::wire_result::{ApiResult, Failure};
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::harness::Harness;

/* an acp id goes only with acp */
fn target(
    agent: AgentKind,
    acp_agent: Option<String>,
) -> Result<(Harness, Option<AcpAgentId>), CoreError> {
    match (agent, acp_agent) {
        (AgentKind::Acp, Some(text)) => Ok((Harness::Acp, Some(agent_id(&text)?))),
        (_, Some(_)) => Err(CoreError::invalid("that agent has no acp id")),
        (agent, None) => Ok((harness_of(agent)?, None)),
    }
}

impl ChatCtx {
    /* the server refuses a stale ordinal */
    fn newest_user_ordinal(&self) -> u64 {
        self.lock()
            .live
            .blocks
            .ordered()
            .filter(|block| matches!(block.kind, BlockKind::UserText { .. }))
            .filter(|block| block.rewound.is_none())
            .map(|block| block.ordinal)
            .max()
            .unwrap_or(0)
    }

    pub async fn switch_real(
        self: &Arc<Self>,
        agent: AgentKind,
        acp_agent: Option<String>,
        model: Option<String>,
    ) -> Result<SwitchedAgent, CoreError> {
        let (harness, acp_agent) = target(agent, acp_agent)?;
        let transport = self.pinned()?;
        let chat = self.chat_id()?;
        let body = SwitchAgentRequest {
            harness,
            acp_agent,
            account: None,
            model: model.filter(|id| id != "default"),
            effort: None,
            fresh: false,
            last_ordinal: self.newest_user_ordinal(),
            expected_agent: self.summary().map(|summary| AgentRef {
                harness: summary.harness,
                acp_agent: summary.acp_agent,
                model: summary.default_model,
                account: summary.account_id,
            }),
        };
        let mut result = api::switch_agent(&transport, chat, &body).await;

        if unknown_to_server(&result) {
            let older = SwitchAgentRequest {
                expected_agent: None,
                ..body
            };

            result = api::switch_agent(&transport, chat, &older).await;
        }

        let moved = result.as_ref().err().is_some_and(|failure| {
            matches!(
                failure.code(),
                Some(ErrorCode::SwitchStale | ErrorCode::SwitchRunning)
            )
        });

        if moved {
            self.reload();
        }

        let reply = self.settle(&transport, result)?;

        self.take_switch(&reply);

        /* the settings revision comes from the list */
        if let Err(error) = self.session.refresh_list().await {
            tracing::debug!(class = error.class(), "list fetch after a switch failed");
        } else {
            adopt_summary(self);
        }

        Ok(SwitchedAgent {
            settings: self.lock().settings.clone(),
            mode_note: reply.switched.pending.and_then(|pending| pending.mode_note),
        })
    }

    /* another device can move this chat */
    pub(crate) fn follow_agent(&self) {
        let moved = self.summary().is_some_and(|summary| {
            let settings = &self.lock().settings;

            agent_kind(summary.harness) != settings.agent
                || summary.acp_agent.as_ref().map(ToString::to_string) != settings.acp_agent
        });

        if moved {
            adopt_summary(self);
        }
    }

    fn take_switch(&self, reply: &SwitchAgentReply) {
        let switched = &reply.switched;
        let mut state = self.lock();
        let settings = &mut state.settings;

        settings.agent = agent_kind(switched.agent.harness);
        settings.acp_agent = switched.agent.acp_agent.as_ref().map(ToString::to_string);
        settings.model.clone_from(&switched.agent.model);
        settings.model_label = shown_id(settings.agent, &switched.agent.model);
        settings.effort.clone_from(&switched.controls.effort);
        settings.permission = permission_kind(switched.controls.permission_mode);
        settings.plan = switched.controls.plan == PlanMode::On;

        drop(state);
        self.changed(&[
            ChatChange::Header,
            ChatChange::Settings,
            ChatChange::Composer,
        ]);
    }

    pub async fn pending_real(&self) -> Result<Option<PendingSwitchView>, CoreError> {
        let transport = self.pinned()?;
        let preview = api::handoff(&transport, self.chat_id()?).await;
        let preview = self.settle(&transport, preview)?;

        Ok(preview.pending.map(|pending| PendingSwitchView {
            agent: agent_kind(pending.from.harness),
            acp_agent: pending.from.acp_agent.as_ref().map(ToString::to_string),
            model: pending.from.model,
        }))
    }
}

#[cfg(test)]
#[path = "chat-live-switch-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "chat-live-switch-label-tests.rs"]
mod label_tests;

/* an older server refuses the new field */
fn unknown_to_server<T>(result: &ApiResult<T>) -> bool {
    matches!(
        result,
        Err(Failure::Rejected { error, .. })
            if error.error == ErrorCode::Invalid && error.message.contains("expected_agent")
    )
}

#[cfg(test)]
#[path = "chat-live-switch-acp-tests.rs"]
mod acp_tests;
