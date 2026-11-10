use markhor_contract::ids::{ApprovalId, ConversationId, QuestionId, ScheduleTaskId};
use uuid::Uuid;

use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::session::session_pinned::Pinned;

fn parse(text: &str, what: &str) -> Result<Uuid, CoreError> {
    Uuid::parse_str(text).map_err(|_| CoreError::Invalid {
        reason: format!("{what} is not a valid id"),
    })
}

pub fn conversation_id(text: &str) -> Result<ConversationId, CoreError> {
    parse(text, "the chat").map(ConversationId)
}

pub fn approval_id(text: &str) -> Result<ApprovalId, CoreError> {
    parse(text, "the approval").map(ApprovalId)
}

pub fn schedule_task_id(text: &str) -> Result<ScheduleTaskId, CoreError> {
    parse(text, "the schedule").map(ScheduleTaskId)
}

pub fn question_id(text: &str) -> Result<QuestionId, CoreError> {
    parse(text, "the question").map(QuestionId)
}

fn replaced() -> CoreError {
    CoreError::invalid("this server was replaced; the chat belongs to the old one")
}

impl Session {
    /* none skips the check: demo has no ticket */
    pub(crate) fn check_ticket(&self, ticket: Option<&str>) -> Result<(), CoreError> {
        let Some(held) = ticket else {
            return Ok(());
        };

        match self.saved_pairing() {
            Some(pairing) if pairing.credential_id == held => Ok(()),
            _ => Err(replaced()),
        }
    }

    /* ticket and chat epoch read together */
    pub(crate) fn epoch_with_ticket(&self, ticket: Option<&str>) -> Result<u64, CoreError> {
        self.check_ticket(ticket)?;

        let state = self.lock();

        match (ticket, state.pairing.as_ref()) {
            (Some(held), Some(each)) if each.credential_id != held => Err(replaced()),
            _ => Ok(state.pairing_gen),
        }
    }

    /* ticket and transport are read under one lock */
    pub(crate) fn pinned_with_ticket(&self, ticket: Option<&str>) -> Result<Pinned, CoreError> {
        self.check_ticket(ticket)?;

        let state = self.lock();

        if let Some(held) = ticket
            && state
                .pairing
                .as_ref()
                .is_some_and(|each| each.credential_id != held)
        {
            return Err(replaced());
        }

        let transport = state.transport.clone().ok_or(CoreError::Unpaired)?;

        Ok(Pinned {
            transport,
            epoch: state.epoch,
        })
    }
}
