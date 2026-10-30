use crate::cache::cache_outbox::Phase;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_newchat::ResumedNewChat;
use crate::inbox::inbox_agent::agent_kind;
use crate::newchat::newchat_unsent::request_of;
use crate::session::session_core::Session;
use std::time::Duration;

const POLL: Duration = Duration::from_millis(250);

impl Session {
    /* the first message still being created, for a sheet that lost its state */
    pub fn resumed_new_chat(&self) -> Option<ResumedNewChat> {
        let record = self
            .uncreated()
            .into_iter()
            .find(|each| each.phase == Phase::Deliver)?;
        let request = request_of(&record)?;

        Some(ResumedNewChat {
            chat_id: record.conversation_id,
            text: request.text,
            project_id: request.project.map(|id| id.to_string()),
            agent: agent_kind(request.harness),
            attachment_ids: request
                .attachments
                .iter()
                .map(ToString::to_string)
                .collect(),
        })
    }

    /* waits for the create of a saved intent: the chat id, or why it did not happen */
    pub async fn await_new_chat(&self, chat_id: &str) -> Result<String, CoreError> {
        let generation = self.outbox.generation();
        let mut seen = false;

        loop {
            if self.outbox.generation() != generation || self.lock().pairing.is_none() {
                return Err(CoreError::Unpaired);
            }

            match self
                .uncreated()
                .into_iter()
                .find(|each| each.conversation_id == chat_id)
            {
                Some(each) if each.phase == Phase::Held => {
                    return Err(CoreError::Offline {
                        reason: "the message was not sent".to_owned(),
                    });
                }
                Some(_) => seen = true,
                None if seen || self.sent_record(chat_id) => return Ok(chat_id.to_owned()),
                None => return Err(CoreError::NotPending),
            }

            tokio::time::sleep(POLL).await;
        }
    }

    /* created: the record lost its create, so the send is under way */
    fn sent_record(&self, chat_id: &str) -> bool {
        let Some(origin) = self.lock().pairing.as_ref().map(|each| each.origin.clone()) else {
            return false;
        };

        self.outbox
            .pending(&origin)
            .is_ok_and(|all| all.iter().any(|each| each.conversation_id == chat_id))
    }
}
