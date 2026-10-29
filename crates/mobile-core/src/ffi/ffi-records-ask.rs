use crate::ffi::ffi_records::AgentKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AllowBlock {
    /* summary may be cut at the server cap */
    TooLong,
    /* this connection is not live */
    NotLive,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ApprovalDetail {
    pub conversation_id: String,
    pub approval_id: String,
    pub chat_title: String,
    pub project_name: Option<String>,
    pub agent: AgentKind,
    pub tool_name: String,
    /* whole text, never truncated here */
    pub summary: String,
    pub summary_bytes: u32,
    /* pending on this live connection and under the cap */
    pub can_allow: bool,
    pub allow_blocked: Option<AllowBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QuestionChoice {
    pub label: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QuestionItem {
    pub id: String,
    pub header: String,
    pub question: String,
    pub options: Vec<QuestionChoice>,
    pub multi_select: bool,
    pub allow_other: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QuestionDetail {
    pub conversation_id: String,
    pub question_id: String,
    pub chat_title: String,
    pub project_name: Option<String>,
    pub agent: AgentKind,
    pub items: Vec<QuestionItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AnswerInput {
    pub item_id: String,
    pub labels: Vec<String>,
    pub other: Option<String>,
}
