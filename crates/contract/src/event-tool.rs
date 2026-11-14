use serde::{Deserialize, Serialize};

use crate::attachment::AttachmentRef;
use crate::ids::BlobId;
use crate::tool_facts::ToolFacts;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCallFacts {
    pub tool_id: String,
    pub name: String,
    pub input_preview: String,
    pub input_blob_id: Option<BlobId>,
    #[serde(default, skip_serializing_if = "ToolFacts::is_default")]
    pub facts: ToolFacts,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolResultFacts {
    pub tool_id: String,
    pub is_error: bool,
    pub output_preview: String,
    pub blob_id: Option<BlobId>,
    /* only when the agent reported it */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    /* kept images; replay restores them */
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<AttachmentRef>,
}
