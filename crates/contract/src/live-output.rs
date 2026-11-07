use serde::{Deserialize, Serialize};

use crate::ids::RunId;

/* sse event names; never journaled */
pub const LIVE_OUTPUT_EVENT: &str = "tool.output";
/* a joining viewer's catch-up: replaces what it holds */
pub const LIVE_TAIL_EVENT: &str = "tool.output_tail";

/* text a running tool just printed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveOutput {
    pub run_id: RunId,
    pub tool_id: String,
    pub text: String,
    /* the event name carries it on the wire */
    #[serde(skip)]
    pub replace: bool,
}
