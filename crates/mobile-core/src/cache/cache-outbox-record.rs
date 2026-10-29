use serde::{Deserialize, Serialize};
use zenro_contract::command::SubmitCommand;
use zenro_contract::ids::CommandId;

/* only Deliver is ever sent; the rest are durable records of a decision */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    #[default]
    Deliver,
    MayHaveRun,
    ResolvePending,
    CancelledUnknown,
    Done,
}

impl Disposition {
    pub fn settled(self) -> bool {
        !matches!(self, Self::Deliver | Self::ResolvePending)
    }
}

/* a send saved before its first POST, retried with the same command id */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredSend {
    pub origin: String,
    pub conversation_id: String,
    pub command: SubmitCommand,
    #[serde(default)]
    pub disposition: Disposition,
    #[serde(default)]
    pub replaced_by: Option<CommandId>,
}

impl StoredSend {
    pub fn new(origin: String, conversation_id: String, command: SubmitCommand) -> Self {
        Self {
            origin,
            conversation_id,
            command,
            disposition: Disposition::Deliver,
            replaced_by: None,
        }
    }
}

/* did a replacement already exist for the original */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    New,
    Again(CommandId),
}

const MAX_SETTLED: usize = 64;

pub fn trim(items: &mut Vec<StoredSend>) {
    let settled = items
        .iter()
        .filter(|each| each.disposition.settled())
        .count();
    let mut drop = settled.saturating_sub(MAX_SETTLED);

    items.retain(|each| {
        let old = drop > 0 && each.disposition.settled();

        drop -= usize::from(old);

        !old
    });
}
