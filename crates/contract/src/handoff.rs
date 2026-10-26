use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::agent_controls::{PermissionMode, PlanMode};
use crate::harness::Harness;
use crate::ids::{BlobId, BlockId, EnvironmentId, NativeSessionId};

/* one agent in a chat; "default": the agent's own model */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentRef {
    pub harness: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    pub model: String,
}

/* "default": the agent's own effort */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlSet {
    pub permission_mode: PermissionMode,
    pub plan: PlanMode,
    pub effort: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SwitchKind {
    Switched,
    /* same agent, new native session */
    Fresh,
    /* the agent's old session was stale or lost */
    StartedFresh,
}

/* waits on the chat until the first turn on the new agent starts */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingSwitch {
    pub from: AgentRef,
    /* what undoing the pick puts back */
    pub from_controls: ControlSet,
    pub kind: SwitchKind,
    /* true: the agent resumes its own session and gets a delta */
    pub resumes: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_note: Option<String>,
}

/* resume none: a fresh native session */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwitchSession {
    pub native_session_id: NativeSessionId,
    pub resume_session_id: Option<NativeSessionId>,
}

/* journaled; rebuild and rewind apply the same payload */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSwitched {
    pub agent: AgentRef,
    pub controls: ControlSet,
    pub session: SwitchSession,
    /* none: the chat is back on the agent its last turn ran on */
    pub pending: Option<PendingSwitch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwitchAgentRequest {
    pub harness: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    /* absent: the agent's own default */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /* absent: the agent's default when the agent changes */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    /* same agent, new native session */
    #[serde(default)]
    pub fresh: bool,
    /* ordinal of the newest user message the client shows */
    pub last_ordinal: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwitchAgentReply {
    pub environment_id: EnvironmentId,
    /* false: the chat was already there */
    pub changed: bool,
    pub switched: AgentSwitched,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BriefView {
    /* exactly what the new agent is sent before the message */
    pub text: String,
    pub tokens: u64,
    pub budget_tokens: u64,
    /* turns left out of the middle to fit the budget */
    pub omitted_turns: u64,
}

/* brief none with no refusal: nothing to hand over */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffPreview {
    pub environment_id: EnvironmentId,
    pub pending: Option<PendingSwitch>,
    pub brief: Option<BriefView>,
    /* the first send is refused with this */
    pub refusal: Option<String>,
}

/* the divider row; the brief is read from its blob */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffFacts {
    pub agent: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    pub model: String,
    pub switch_kind: SwitchKind,
    /* none: no brief was sent */
    pub brief_tokens: Option<u64>,
    pub brief_blob_id: Option<BlobId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_note: Option<String>,
}

/* journaled on the switch's first turn */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handoff {
    pub block_id: BlockId,
    #[serde(flatten)]
    pub facts: HandoffFacts,
}
