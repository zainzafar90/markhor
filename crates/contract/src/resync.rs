use serde::{Deserialize, Serialize};

use crate::ids::{EnvironmentId, JournalGeneration};

/* sent on the stream, never journaled */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResyncRequired {
    pub environment_id: EnvironmentId,
    pub journal_generation: JournalGeneration,
    pub reason: String,
}

/* sent as the stream's first retry field */
pub const STREAM_RETRY_MS: u64 = 2_000;
