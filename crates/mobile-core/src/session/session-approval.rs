use std::sync::Arc;

use zenro_contract::block::BlockKind;
use zenro_contract::reply::ErrorCode;
use zenro_contract::write::Decision;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_ask::ApprovalDetail;
use crate::inbox::inbox_agent::agent_kind;
use crate::inbox::inbox_ask::{allow_rule, pending_approval};
use crate::session::session_core::Session;
use crate::session::session_ids::{approval_id, conversation_id};
use crate::wire::wire_api_reads::{self as reads, PAGE_LIMIT};
use crate::wire::wire_api_writes as writes;

const NO_TITLE: &str = "Chat";

impl Session {
    /* the one place an approval is read whole; Allow starts here */
    pub async fn approval_detail(
        self: &Arc<Self>,
        chat: &str,
    ) -> Result<ApprovalDetail, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.transport()?;
        let page = self.guard(reads::blocks(&transport, id, PAGE_LIMIT).await)?;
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
        let live = state.connection == ConnectionState::Connected;
        let (can_allow, allow_blocked) = allow_rule(summary.len(), live);
        let known = state.chat(chat);
        let detail = ApprovalDetail {
            conversation_id: chat.to_owned(),
            approval_id: key.clone(),
            chat_title: known.map_or(NO_TITLE.to_owned(), |each| each.title.clone()),
            project_name: known.and_then(|each| state.project_name(each)),
            agent: known.map_or(crate::ffi::ffi_records::AgentKind::Claude, |each| {
                agent_kind(each.harness)
            }),
            tool_name: tool_name.clone(),
            summary: summary.clone(),
            summary_bytes: u32::try_from(summary.len()).unwrap_or(u32::MAX),
            can_allow,
            allow_blocked,
        };

        if can_allow {
            state.confirmed.insert(key, ());
        } else {
            state.confirmed.remove(&key);
        }

        Ok(detail)
    }

    fn is_confirmed(&self, approval: &str) -> bool {
        let state = self.lock();

        state.connection == ConnectionState::Connected && state.confirmed.contains_key(approval)
    }

    /* Allow only for an approval this connection showed whole */
    pub async fn decide_approval(
        self: &Arc<Self>,
        approval: &str,
        allow: bool,
    ) -> Result<(), CoreError> {
        let id = approval_id(approval)?;

        if allow && !self.is_confirmed(approval) {
            return Err(CoreError::invalid(
                "Open the approval again before allowing it.",
            ));
        }

        let decision = if allow {
            Decision::Allow
        } else {
            Decision::Deny
        };
        let transport = self.transport()?;
        let result = writes::decide_approval(&transport, id, decision).await;

        self.lock().confirmed.remove(approval);
        self.request_refresh(0);

        match result {
            Err(failure) if failure.code() == Some(ErrorCode::ApprovalResolved) => {
                Err(CoreError::NotPending)
            }
            other => self.guard(other).map(|_| ()),
        }
    }
}
