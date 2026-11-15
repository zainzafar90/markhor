use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_ask::QuestionItem;
use crate::ffi::ffi_records_inbox::CardStatus;
use crate::ffi::ffi_records_show::FileCardFile;
use crate::ffi::ffi_records_step::{StepImages, ToolLine};
use crate::rich::rich_model::RichBlock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct ChatChangeSet {
    pub rows: bool,
    pub header: bool,
    pub composer: bool,
    pub settings: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ChatHeader {
    pub conversation_id: String,
    pub project_name: Option<String>,
    pub title: String,
    pub status: CardStatus,
    pub agent: AgentKind,
    pub context_percent: Option<u8>,
    pub running: bool,
    pub stop_available: bool,
    pub has_older: bool,
    pub updating: bool,
    /* at most 20; the line counts background_total */
    pub background_tasks: Vec<TaskLine>,
    pub background_total: u32,
    /* total less the wake-up, which only waits */
    pub background_running: u32,
    /* epoch ms; none: nothing pending or an older server */
    pub wakeup_at: Option<u64>,
    /* the last run's end; none: never ran */
    pub last_model_at: Option<String>,
    /* context size then; none: unknown */
    pub context_tokens: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TaskKind {
    Command,
    Agent,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TaskLine {
    pub id: String,
    pub kind: TaskKind,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RowInsert {
    pub key: String,
    pub index: u32,
}

/* apply removed, then inserted by ascending index */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RowDelta {
    pub revision: u64,
    pub reset: bool,
    pub total: u32,
    /* filled only when reset is true */
    pub keys: Vec<String>,
    pub inserted: Vec<RowInsert>,
    pub updated: Vec<String>,
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SendState {
    Sending,
    Queued,
    Steering,
    Sent,
    Failed,
    /* not being sent; retry reuses the command id */
    Unconfirmed,
    /* the server refused it; edit or discard */
    Rejected,
    /* discard is reading the server's side first */
    Checking,
    /* ran unknown: only mark done or cancel */
    DispatchUnknown,
    /* row stays as a record */
    Cancelled,
    /* run ended unfinished; retry asks the server */
    Interrupted,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AttachmentView {
    pub attachment_id: String,
    pub name: String,
    pub mime: String,
    pub is_image: bool,
    pub size: u64,
    pub upload: crate::chat::chat_upload_phase::UploadPhase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AskState {
    Pending,
    Allowed,
    Denied,
    Answered,
    Skipped,
    Expired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum RunEndKind {
    Completed,
    Failed,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum RowBody {
    User {
        text: String,
        attachments: Vec<AttachmentView>,
        state: SendState,
        command_id: Option<String>,
        sent_at: Option<String>,
        /* what recovery found, shown under the message */
        recovery: Vec<String>,
        /* absent until a run started the message */
        agent: Option<AgentKind>,
    },
    Assistant {
        blocks: Vec<RichBlock>,
        streaming: bool,
    },
    Reasoning {
        summary: String,
        text: String,
    },
    ToolGroup {
        title: String,
        tools: Vec<ToolLine>,
        running: bool,
        /* first three of the group's kept images */
        images: StepImages,
    },
    Approval {
        conversation_id: String,
        approval_id: String,
        tool_name: String,
        summary: String,
        state: AskState,
        origin: Option<String>,
    },
    Question {
        conversation_id: String,
        question_id: String,
        headline: String,
        items: Vec<QuestionItem>,
        state: AskState,
    },
    RunEnd {
        kind: RunEndKind,
        label: String,
    },
    Notice {
        text: String,
    },
    Compaction {
        label: String,
    },
    ForkSeam {
        source_conversation_id: String,
        source_title: String,
    },
    AgentSwitch {
        label: String,
    },
    /* stands alone; survives a fold */
    FileCard {
        files: Vec<FileCardFile>,
        caption: Option<String>,
    },
    /* the buttons live in the closing box */
    NextStep {
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ChatRow {
    pub key: String,
    pub revision: u64,
    pub body: RowBody,
}
