use crate::tool_image::ToolImage;

/* one tool step of a self-started burst */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParkedStep {
    Call {
        tool_id: String,
        name: String,
        input: String,
    },
    /* images bounded by the adapter, as in a turn */
    Result {
        tool_id: String,
        is_error: bool,
        output: String,
        images: Vec<ToolImage>,
    },
}

pub const INTERRUPTED_STEP_TEXT: &str = "The agent stopped before this tool reported a result.";

impl ParkedStep {
    /* an open call the agent never finished */
    pub fn interrupted(tool_id: String) -> Self {
        Self::Result {
            tool_id,
            is_error: true,
            output: INTERRUPTED_STEP_TEXT.to_owned(),
            images: Vec::new(),
        }
    }
}
