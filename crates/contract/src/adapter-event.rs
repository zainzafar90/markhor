use crate::adapter::TurnEndStatus;
use crate::agent_commands::AgentCommand;
use crate::context_window::{CompactTrigger, Compaction, ContextFill};
use crate::ids::{CommandId, NativeSessionId};
use crate::mcp_server_state::McpServerState;
use crate::question::AgentQuestion;
use crate::run_end::{EndReason, RunNotice};
use crate::subagent_update::SubagentUpdate;
use crate::tool_image::ToolImage;
use crate::usage::Usage;
use crate::usage_limits::ObservedLimits;

#[derive(Debug, Clone, PartialEq)]
pub enum AdapterEvent {
    SessionStarted {
        native_session_id: NativeSessionId,
        model: String,
    },
    /* the agent switched model mid-session */
    ModelChanged(String),
    TextDelta(String),
    ReasoningDelta(String),
    ToolCall {
        tool_id: String,
        name: String,
        input: String,
    },
    /* a running tool's new name and whole input */
    ToolUpdate {
        tool_id: String,
        name: String,
        input: String,
    },
    ToolResult {
        tool_id: String,
        is_error: bool,
        output: String,
    },
    /* sent before its result; bounded by the adapter */
    ToolImages {
        tool_id: String,
        images: Vec<ToolImage>,
    },
    /* sent before its result */
    ToolExit {
        tool_id: String,
        code: i32,
    },
    /* live only; the result stays the record */
    ToolOutput {
        tool_id: String,
        delta: String,
        /* delta is the whole output so far */
        replace: bool,
    },
    Usage(Usage),
    /* fill after the turn's last model call */
    Context(ContextFill),
    /* live only; Compacted or the end clears it */
    Compacting(CompactTrigger),
    Compacted(Compaction),
    /* one server's state, newest wins */
    McpServer(McpServerState),
    /* full list; absent servers are gone */
    McpSnapshot(Vec<McpServerState>),
    LimitsObserved(ObservedLimits),
    /* a mid-turn list; replaces the cached one */
    Commands(Vec<AgentCommand>),
    ApprovalRequested {
        native_id: String,
        tool_name: String,
        summary: String,
        can_allow_session: bool,
        /* sub-agent label; only Claude reports it */
        origin: Option<String>,
    },
    /* native reply remembering the grant was written */
    ApprovalSessionGranted {
        native_id: String,
    },
    QuestionAsked {
        native_id: String,
        questions: Vec<AgentQuestion>,
    },
    /* the agent took this steer into the turn */
    SteerDelivered {
        command_id: CommandId,
    },
    /* the agent refused it: the server queues it */
    SteerRefused {
        command_id: CommandId,
        reason: String,
    },
    /* the agent may hold it: never requeued */
    SteerUnknown {
        command_id: CommandId,
        reason: String,
    },
    /* agent's turn id, kept for later cuts */
    NativeTurn {
        turn_ref: String,
    },
    /* a sub-agent started, progressed or ended */
    Subagent(SubagentUpdate),
    /* sent just before a Completed end */
    Parked,
    /* shown in the chat as its own line */
    Notice(RunNotice),
    /* proven: resume target gone, prompt unread; Ended follows */
    ResumeLost,
    /* sent just before its Failed or Interrupted end */
    EndReason(EndReason),
    Ended {
        status: TurnEndStatus,
        error: Option<String>,
    },
}
