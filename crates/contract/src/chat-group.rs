use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::agent_controls::PermissionMode;
use crate::harness::Harness;
use crate::ids::{
    AttachmentId, CommandId, ConversationId, EnvironmentId, GroupId, ProjectId, WorktreeId,
};

pub const MIN_GROUP_TARGETS: usize = 2;
pub const MAX_GROUP_TARGETS: usize = 4;

/* in_folder: every target must be in ask mode */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupPlacement {
    Worktree,
    InFolder,
}

impl GroupPlacement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Worktree => "worktree",
            Self::InFolder => "in_folder",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Worktree, Self::InFolder]
            .into_iter()
            .find(|placement| placement.as_str() == text)
    }
}

/* ids are the client's; a retry replays */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupTarget {
    pub conversation_id: ConversationId,
    pub command_id: CommandId,
    pub harness: Harness,
    /* acp only: which configured agent */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub effort: Option<String>,
    /* absent: the agent's own start mode; never raised */
    #[serde(default)]
    pub permission_mode: Option<PermissionMode>,
}

/* targets[0] is the open empty chat */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateChatGroup {
    pub group_id: GroupId,
    pub text: String,
    #[serde(default)]
    pub project_id: Option<ProjectId>,
    pub placement: GroupPlacement,
    pub targets: Vec<GroupTarget>,
    /* uploaded once, to targets[0]'s chat */
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<AttachmentId>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub images_as_files: bool,
    /* worktree placement: the base every target branches from */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupMemberState {
    Started,
    Failed,
}

impl GroupMemberState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Failed => "failed",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Started, Self::Failed]
            .into_iter()
            .find(|state| state.as_str() == text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupMemberView {
    pub position: u32,
    pub conversation_id: ConversationId,
    pub command_id: CommandId,
    /* "Codex", or "Claude #2" when two targets match */
    pub label: String,
    pub harness: Harness,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub state: GroupMemberState,
    /* failed only; retry with same ids starts it */
    pub failure: Option<String>,
    pub worktree_id: Option<WorktreeId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatGroupView {
    pub group_id: GroupId,
    pub title: String,
    pub placement: GroupPlacement,
    pub project_id: Option<ProjectId>,
    pub created_at: String,
    pub members: Vec<GroupMemberView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatGroupReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub group: ChatGroupView,
}

/* open groups only: not kept, 2+ members shown */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatGroupList {
    pub environment_id: EnvironmentId,
    pub groups: Vec<ChatGroupView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeepGroupChat {
    pub conversation_id: ConversationId,
}

/* worktrees stay for safe cleanup; none removed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscardedGroupChat {
    pub conversation_id: ConversationId,
    pub worktree_id: Option<WorktreeId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeepGroupReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub group_id: GroupId,
    pub kept: ConversationId,
    pub archived: Vec<DiscardedGroupChat>,
}
