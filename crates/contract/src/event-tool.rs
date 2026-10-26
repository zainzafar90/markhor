use serde::{Deserialize, Serialize};

use crate::ids::BlobId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCallFacts {
    pub tool_id: String,
    pub name: String,
    pub input_preview: String,
    pub input_blob_id: Option<BlobId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolResultFacts {
    pub tool_id: String,
    pub is_error: bool,
    pub output_preview: String,
    pub blob_id: Option<BlobId>,
}
