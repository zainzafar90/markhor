use std::sync::{Arc, OnceLock};

use markhor_contract::adapter::{AdapterNote, AdapterNotes};
use markhor_contract::background_task::BackgroundTask;
use markhor_contract::ids::ConversationId;

/* set once at start; turns copy the sender */
#[derive(Clone, Default)]
pub struct NoteSlot(Arc<OnceLock<AdapterNotes>>);

impl NoteSlot {
    pub fn attach(&self, notes: AdapterNotes) {
        if self.0.set(notes).is_err() {
            tracing::warn!("codex notes were already attached");
        }
    }

    pub fn get(&self) -> Option<AdapterNotes> {
        self.0.get().cloned()
    }
}

/* a parked agent's task lists, told for its chat */
pub struct ChatNotes {
    pub conversation_id: ConversationId,
    pub notes: Option<AdapterNotes>,
}

impl ChatNotes {
    pub async fn tasks(&self, tasks: Vec<BackgroundTask>) {
        let Some(notes) = &self.notes else {
            return;
        };
        let note = AdapterNote::BackgroundTasks {
            conversation_id: self.conversation_id,
            tasks,
        };

        if notes.send(note).await.is_err() {
            tracing::warn!(conversation_id = %self.conversation_id, "parked note had no listener");
        }
    }
}
