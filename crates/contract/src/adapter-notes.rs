use tokio::sync::mpsc;

use crate::ids::ConversationId;

/* told outside any turn */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterNote {
    /* serves many turns; boot stops a leftover */
    SharedProcess {
        process_group: u32,
    },
    /* a parked agent's own turn wrote this */
    ParkedReply {
        conversation_id: ConversationId,
        text: String,
    },
}

pub type AdapterNotes = mpsc::Sender<AdapterNote>;
