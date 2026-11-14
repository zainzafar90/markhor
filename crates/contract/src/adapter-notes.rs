use std::sync::{Arc, Mutex};

use tokio::sync::{mpsc, oneshot};

use crate::background_task::BackgroundTask;
use crate::ids::{ConversationId, RunId};
use crate::parked_step::ParkedStep;
use crate::subagent_update::SubagentUpdate;

/* told outside any turn */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterNote {
    /* serves many turns; boot stops a leftover */
    SharedProcess {
        process_group: u32,
        recorded: Recorded,
    },
    /* a parked agent's own turn wrote this */
    ParkedReply {
        conversation_id: ConversationId,
        text: String,
    },
    /* burst_id rides as run_id; no command */
    ParkedStep {
        conversation_id: ConversationId,
        burst_id: RunId,
        step: ParkedStep,
    },
    /* a background child moved after its turn ended */
    ParkedSubagent {
        conversation_id: ConversationId,
        update: SubagentUpdate,
    },
    /* whole list; empty means agent gone */
    BackgroundTasks {
        conversation_id: ConversationId,
        tasks: Vec<BackgroundTask>,
    },
    Awake {
        conversation_id: ConversationId,
        awake: bool,
    },
    /* the agent's own wake-up, epoch ms; none: cleared */
    Wakeup {
        conversation_id: ConversationId,
        due_ms: Option<u64>,
    },
}

pub type AdapterNotes = mpsc::Sender<AdapterNote>;

pub type RecordedResult = Result<(), String>;

/* the first settle wins; a note stays cloneable */
#[derive(Debug, Clone)]
pub struct Recorded(Arc<Mutex<Option<oneshot::Sender<RecordedResult>>>>);

impl Recorded {
    pub fn pair() -> (Self, oneshot::Receiver<RecordedResult>) {
        let (sender, receiver) = oneshot::channel();

        (Self(Arc::new(Mutex::new(Some(sender)))), receiver)
    }

    pub fn settle(&self, result: RecordedResult) {
        let sender = match self.0.lock() {
            Ok(mut slot) => slot.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        };

        if let Some(sender) = sender
            && sender.send(result).is_err()
        {
            tracing::debug!("shared process registration had no waiter");
        }
    }
}

impl PartialEq for Recorded {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Recorded {}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_first_settle_reaches_the_waiter_and_a_clone_shares_it() {
        let (recorded, waiter) = Recorded::pair();
        let copy = recorded.clone();

        copy.settle(Err("disk full".to_owned()));
        recorded.settle(Ok(()));

        assert_eq!(waiter.await, Ok(Err("disk full".to_owned())));
        assert_eq!(recorded, copy);
    }

    #[tokio::test]
    async fn a_dropped_note_leaves_the_waiter_with_a_closed_channel() {
        let (recorded, waiter) = Recorded::pair();

        drop(recorded);

        assert!(waiter.await.is_err());
    }
}
