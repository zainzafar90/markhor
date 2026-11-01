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

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ResumedNewChat {
    pub chat_id: String,
    pub text: String,
    pub project_id: Option<String>,
    pub agent: AgentKind,
    pub attachment_ids: Vec<String>,
}
