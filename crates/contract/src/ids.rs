use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! uuid_id {
    ($name:ident) => {
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            pub fn new_v7() -> Self {
                Self(Uuid::now_v7())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

uuid_id!(EnvironmentId);
uuid_id!(ConversationId);
uuid_id!(CommandId);
uuid_id!(RunId);
uuid_id!(ApprovalId);
uuid_id!(QuestionId);
uuid_id!(ProjectId);
uuid_id!(WorktreeId);
uuid_id!(ScriptRunId);
uuid_id!(StashId);
uuid_id!(AttachmentId);
uuid_id!(ScheduleTaskId);
uuid_id!(ScheduleRunId);
uuid_id!(GroupId);
uuid_id!(TerminalId);
uuid_id!(AccountId);
uuid_id!(TransferId);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NativeSessionId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlobId(pub String);

/* gapless per environment; the SSE cursor */
pub type Seq = u64;

pub type Revision = u64;

pub type JournalGeneration = u64;
