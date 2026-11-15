use markhor_contract::context_window::CompactTrigger;
use serde_json::Value;

use crate::failure::Failure;
use crate::payload::Tokens;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Text,
    Reasoning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Native {
    Succeeded,
    Failed(Failure),
    Interrupted,
    /* Markhor stopped a provider retry storm */
    GaveUp(Failure),
}

#[derive(Debug, Clone, PartialEq)]
pub enum BusEvent {
    ExecutionStarted,
    ExecutionEnded(Native),
    StepEnded {
        message: String,
        tokens: Tokens,
    },
    /* title and compaction calls outside any step */
    SideUsage {
        id: String,
        tokens: Tokens,
    },
    /* the session's running total */
    SessionTotal(Tokens),
    CompactionStarted(CompactTrigger),
    Compacted,
    CompactionFailed(Failure),
    Retry {
        attempt: u64,
        failure: Failure,
    },
    Delta {
        message: String,
        kind: Kind,
        text: String,
    },
    ToolNamed {
        tool: String,
        name: String,
    },
    ToolCalled {
        tool: String,
        input: String,
    },
    /* a running shell tool names its shell */
    ToolShell {
        tool: String,
        shell: String,
    },
    ToolDone {
        tool: String,
        is_error: bool,
        output: String,
    },
    Permission(Asked),
    PermissionSettled {
        id: String,
    },
    Question {
        id: String,
    },
    Form {
        id: String,
        title: String,
        fields: Value,
    },
    ChildCreated {
        parent: String,
    },
    InboxDelivered(String),
    InboxCancelled(String),
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SteerNote {
    Delivered(String),
    Cancelled(String),
    /* a new execution owns the held end */
    Resumed,
}

/* Permission.Request has no tool input */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub id: String,
    pub action: String,
    pub tool: Option<String>,
    pub resources: Vec<String>,
    pub metadata: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub session: String,
    pub event: BusEvent,
}
