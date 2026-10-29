use std::sync::Arc;

use zenro_contract::block::BlockKind;
use zenro_contract::reply::ErrorCode;
use zenro_contract::write::Decision;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_ask::ApprovalDetail;
use crate::inbox::inbox_agent::agent_kind;
use crate::inbox::inbox_ask::pending_approval;
use crate::session::session_core::{Pinned, Session};
use crate::session::session_ids::{approval_id, conversation_id};
use crate::wire::wire_api_reads::{self as reads, PAGE_LIMIT};
use crate::wire::wire_api_writes as writes;

const NO_TITLE: &str = "Chat";

impl Session {
    pub async fn approval_detail(
        self: &Arc<Self>,
        chat: &str,
    ) -> Result<ApprovalDetail, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.transport()?;
        let started_on = self.lock().link;
        let page = self.guard(&transport, reads::blocks(&transport, id, PAGE_LIMIT).await)?;
        let Some(block) = pending_approval(&page.blocks) else {
            self.request_refresh(0);

            return Err(CoreError::NotPending);
        };
        let BlockKind::Approval {
            approval_id,
            tool_name,
            summary,
            ..
        } = &block.kind
        else {
            return Err(CoreError::internal(
                "a pending approval was not an approval",
            ));
        };
        let key = approval_id.to_string();
        let mut state = self.lock();

        if state.epoch != transport.epoch {
            return Err(CoreError::Unpaired);
        }

        let (can_allow, allow_blocked) = state.confirm(&key, started_on, summary.len());
        let known = state.chat(chat);

        Ok(ApprovalDetail {
            conversation_id: chat.to_owned(),
            approval_id: key,
            chat_title: known.map_or(NO_TITLE.to_owned(), |each| each.title.clone()),
            project_name: known.and_then(|each| state.project_name(each)),
            agent: known.map_or(AgentKind::Claude, |each| agent_kind(each.harness)),
            tool_name: tool_name.clone(),
            summary: summary.clone(),
            summary_bytes: u32::try_from(summary.len()).unwrap_or(u32::MAX),
            can_allow,
            allow_blocked,
        })
    }

    fn allow_ticket(&self, approval: &str) -> Result<Pinned, CoreError> {
        let mut state = self.lock();

        if !state.take_confirmation(approval) {
            return Err(CoreError::invalid(
                "Open the approval again before allowing it.",
            ));
        }

        let transport = state.transport.clone().ok_or(CoreError::Unpaired)?;

        Ok(Pinned {
            transport,
            epoch: state.epoch,
        })
    }

    pub async fn decide_approval(
        self: &Arc<Self>,
        approval: &str,
        allow: bool,
    ) -> Result<(), CoreError> {
        let id = approval_id(approval)?;
        let (decision, transport) = if allow {
            (Decision::Allow, self.allow_ticket(approval)?)
        } else {
            self.lock().confirmed.remove(approval);

            (Decision::Deny, self.transport()?)
        };
        let result = writes::decide_approval(&transport, id, decision).await;

        self.request_refresh(0);

        match result {
            Err(failure) if failure.code() == Some(ErrorCode::ApprovalResolved) => {
                Err(CoreError::NotPending)
            }
            other => self.guard(&transport, other).map(|_| ()),
        }
    }
}
