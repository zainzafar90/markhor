use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId};

/* per chat, shared by every paired device */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationMarks {
    /* output at or below this seq is seen */
    pub seen_seq: u64,
    pub pinned: bool,
    pub snooze: Option<Snooze>,
    /* resume at limit reset; omitted when off */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto_resume: bool,
    /* never shelved, on every device; omitted when off */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_on_deck: bool,
    /* custom place in its project; omitted: default order */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<u64>,
}

/* hidden until output after after_seq, or until */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snooze {
    pub after_seq: u64,
    /* null: only new output wakes it */
    pub until: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mark", rename_all = "snake_case", deny_unknown_fields)]
pub enum MarkChange {
    Seen {
        seq: u64,
    },
    Pin {
        pinned: bool,
    },
    Snooze {
        until: Option<String>,
    },
    Wake {},
    AutoResume {
        auto_resume: bool,
    },
    KeepOnDeck {
        keep_on_deck: bool,
    },
    /* beside target, same project */
    Move {
        target: ConversationId,
        place: MovePlace,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MovePlace {
    Before,
    After,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarksReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub conversation_id: ConversationId,
    pub marks: ConversationMarks,
}
