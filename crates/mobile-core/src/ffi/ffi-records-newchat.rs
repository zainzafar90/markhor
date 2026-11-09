use crate::ffi::ffi_records::AgentKind;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ProjectOption {
    pub id: String,
    pub name: String,
    pub path_label: String,
    pub default_agent: AgentKind,
    pub last_active_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ServerProjects {
    pub server_id: String,
    pub name: String,
    pub online: bool,
    pub projects: Vec<ProjectOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FolderEntry {
    pub name: String,
    pub is_git_repo: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FolderPage {
    /* empty at the home folder */
    pub path: String,
    pub absolute_path: String,
    pub entries: Vec<FolderEntry>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct AgentOption {
    pub agent: AgentKind,
    pub is_default: bool,
}

/* one ACP agent the server runs */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AcpAgentOption {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ResumedNewChat {
    pub chat_id: String,
    pub text: String,
    pub project_id: Option<String>,
    pub agent: AgentKind,
    pub attachment_ids: Vec<String>,
    pub acp_agent: Option<String>,
    pub model: Option<String>,
    pub base_branch: Option<String>,
}

/* absent fields keep the server's own choice */
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct NewChatChoices {
    pub model: Option<String>,
    /* the base branch for a new worktree */
    pub base_branch: Option<String>,
    /* refused once this pairing is replaced */
    pub ticket: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BranchOption {
    pub name: String,
    pub is_remote: bool,
    pub is_current: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BranchList {
    /* none on a detached head */
    pub current: Option<String>,
    /* what an untouched chat starts from */
    pub starts_from: Option<String>,
    pub branches: Vec<BranchOption>,
}
