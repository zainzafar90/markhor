use std::sync::Arc;

use markhor_contract::block::BlockKind;
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::Decision;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{AgentKind, ConnectionState};
use crate::ffi::ffi_records_ask::ApprovalDetail;
use crate::inbox::inbox_agent::agent_kind;
use crate::inbox::inbox_ask::pending_approval;
use crate::session::session_core::Session;
use crate::session::session_ids::{approval_id, conversation_id};
use crate::session::session_pinned::{AllowTicket, Pinned, unless_cancelled};
use crate::wire::wire_api_reads::{self as reads, PAGE_LIMIT};
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_result::ApiResult;
use markhor_contract::ids::ApprovalId;
use markhor_contract::write::ApprovalReply;

const NO_TITLE: &str = "Chat";

impl Session {
    pub async fn approval_detail(
        self: &Arc<Self>,
        chat: &str,
        ticket: Option<&str>,
    ) -> Result<ApprovalDetail, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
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
            origin,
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
            origin: origin.clone(),
            can_allow,
            allow_blocked,
        })
    }

    pub(crate) fn allow_ticket(&self, approval: &str) -> Result<AllowTicket, CoreError> {
        let mut state = self.lock();

        if !state.take_confirmation(approval) {
            return Err(CoreError::invalid(
                "Open the approval again before allowing it.",
            ));
        }

        let transport = state.transport.clone().ok_or(CoreError::Unpaired)?;

        Ok(AllowTicket {
            pinned: Pinned {
                transport,
                epoch: state.epoch,
            },
            link: state.link,
            issued_on: state.marks,
            cancelled: state.link_tx.subscribe(),
        })
    }

    pub(crate) async fn send_allow(
        &self,
        ticket: AllowTicket,
        id: ApprovalId,
    ) -> Option<(Pinned, ApiResult<ApprovalReply>)> {
        let AllowTicket {
            pinned,
            link,
            issued_on,
            mut cancelled,
        } = ticket;
        let _gate = self.gate.read().await;

        {
            let state = self.lock();

            if state.needs_bump
                || state.link != link
                || state.epoch != pinned.epoch
                || state.connection != ConnectionState::Connected
            {
                return None;
            }
        }

        #[cfg(test)]
        self.pause_after_gate().await;

        let send = writes::decide_approval(&pinned, id, Decision::Allow);
        let result = unless_cancelled(issued_on, &mut cancelled, send).await?;

        Some((pinned, result))
    }

    #[cfg(test)]
    async fn pause_after_gate(&self) {
        let hold = self
            .hold_after_gate
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();

        if let Some(hold) = hold {
            hold.reached.notify_one();
            hold.proceed.notified().await;
        }
    }

    pub async fn decide_approval(
        self: &Arc<Self>,
        approval: &str,
        allow: bool,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let id = approval_id(approval)?;
        let pinned = self.pinned_with_ticket(ticket)?;
        let (transport, result) = if allow {
            let issued = self.allow_ticket(approval)?;

            if issued.pinned.epoch != pinned.epoch {
                return Err(CoreError::invalid(
                    "The connection changed; open the approval again.",
                ));
            }

            match self.send_allow(issued, id).await {
                Some(sent) => sent,
                None => {
                    self.request_refresh(0);

                    return Err(CoreError::invalid(
                        "The connection changed; open the approval again.",
                    ));
                }
            }
        } else {
            self.lock().confirmed.remove(approval);

            let result = writes::decide_approval(&pinned, id, Decision::Deny).await;

            (pinned, result)
        };

        self.request_refresh(0);

        match result {
            Err(failure) if failure.code() == Some(ErrorCode::ApprovalResolved) => {
                Err(CoreError::NotPending)
            }
            other => self.guard(&transport, other).map(|_| ()),
        }
    }
}
