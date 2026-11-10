use std::sync::Arc;

use markhor_contract::conversation_marks::{ConversationMarks, MarkChange};
use markhor_contract::ids::ConversationId;
use markhor_contract::schedule_task::ResumeOffer;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_resume::{ResumeArmed, ResumeState};
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;
use crate::session::session_state::State;
use crate::wire::wire_api_reads as reads;

pub fn resume_state(auto_resume: bool, offer: Option<ResumeOffer>) -> ResumeState {
    let Some(offer) = offer else {
        return ResumeState {
            auto_resume,
            offered: false,
            resets_at: None,
            armed: None,
        };
    };

    ResumeState {
        auto_resume,
        offered: true,
        resets_at: Some(offer.resets_at),
        armed: offer.armed.map(|armed| ResumeArmed {
            task_id: armed.task_id.to_string(),
            resumes_at: armed.resumes_at,
        }),
    }
}

impl State {
    /* the server's reply, before the background refresh lands */
    pub fn apply_marks(&mut self, id: ConversationId, marks: ConversationMarks) {
        if let Some(chat) = self
            .chats
            .iter_mut()
            .find(|each| each.conversation_id == id)
        {
            chat.marks = marks;
        }
    }
}

impl Session {
    pub async fn resume_state(
        self: &Arc<Self>,
        chat: &str,
        ticket: Option<&str>,
    ) -> Result<ResumeState, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self.guard(&transport, reads::resume_offer(&transport, id).await)?;
        let auto_resume = self
            .lock()
            .chats
            .iter()
            .find(|each| each.conversation_id == id)
            .is_some_and(|each| each.marks.auto_resume);

        Ok(resume_state(auto_resume, reply.offer))
    }

    pub async fn set_auto_resume(
        self: &Arc<Self>,
        chat: &str,
        on: bool,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let change = MarkChange::AutoResume { auto_resume: on };

        self.mark(chat, change, ticket).await
    }
}
