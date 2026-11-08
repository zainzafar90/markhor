use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::agent_controls::{PermissionMode, PlanMode};
use crate::harness::Harness;
use crate::ids::{AccountId, BlobId, BlockId, EnvironmentId, NativeSessionId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentRef {
    pub harness: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    pub model: String,
    /* none: the Default account */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<AccountId>,
}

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
    Fresh,
    StartedFresh,
    /* native session stayed on the old machine */
    Moved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingSwitch {
    pub from: AgentRef,
    pub from_controls: ControlSet,
    pub kind: SwitchKind,
    pub resumes: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_note: Option<String>,
    /* the machine a moved chat came from */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwitchSession {
    pub native_session_id: NativeSessionId,
    pub resume_session_id: Option<NativeSessionId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSwitched {
    pub agent: AgentRef,
    pub controls: ControlSet,
    pub session: SwitchSession,
    pub pending: Option<PendingSwitch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwitchAgentRequest {
    pub harness: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    /* none: the Default account */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<AccountId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    #[serde(default)]
    pub fresh: bool,
    pub last_ordinal: u64,
    /* the chat's agent when the sheet opened */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_agent: Option<AgentRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwitchAgentReply {
    pub environment_id: EnvironmentId,
    pub changed: bool,
    pub switched: AgentSwitched,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BriefView {
    pub text: String,
    pub tokens: u64,
    pub budget_tokens: u64,
    pub omitted_turns: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffPreview {
    pub environment_id: EnvironmentId,
    pub pending: Option<PendingSwitch>,
    pub brief: Option<BriefView>,
    pub refusal: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffFacts {
    pub agent: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    pub model: String,
    /* the account's label when the switch was made */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    pub switch_kind: SwitchKind,
    pub brief_tokens: Option<u64>,
    pub brief_blob_id: Option<BlobId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handoff {
    pub block_id: BlockId,
    #[serde(flatten)]
    pub facts: HandoffFacts,
}
