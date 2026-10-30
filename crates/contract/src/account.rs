use serde::{Deserialize, Serialize};

use crate::agent_cli::SignInState;
use crate::harness::Harness;
use crate::ids::{AccountId, EnvironmentId};

pub const MAX_LABEL_CHARS: usize = 40;

/* the one variable that points an agent at its config folder */
pub fn config_env_var(harness: Harness) -> Option<&'static str> {
    match harness {
        Harness::Claude => Some("CLAUDE_CONFIG_DIR"),
        Harness::Codex => Some("CODEX_HOME"),
        Harness::Pi => Some("PI_CODING_AGENT_DIR"),
        Harness::Cursor => Some("CURSOR_CONFIG_DIR"),
        Harness::Opencode | Harness::Acp | Harness::Fake => None,
    }
}

/* never carries a credential; the folder is a path only */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountView {
    pub account_id: AccountId,
    pub harness: Harness,
    pub label: String,
    pub folder: String,
    pub created_at: String,
    pub sign_in: SignInState,
    /* the CLI's own account label */
    pub signed_in_as: Option<String>,
    /* null: not checked since the server started */
    pub checked_at: Option<String>,
    /* typed into a terminal; sets the folder variable */
    pub login_command: String,
    /* chats that are not archived */
    pub chats: u64,
}

/* a folder under the accounts dir with no row: a crash between the two */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoundFolder {
    pub harness: Harness,
    pub folder: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountList {
    pub environment_id: EnvironmentId,
    pub accounts: Vec<AccountView>,
    pub found: Vec<FoundFolder>,
}

/* no folder: Markhor makes an empty one under its data dir */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddAccountRequest {
    pub harness: Harness,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenameAccountRequest {
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountReply {
    pub environment_id: EnvironmentId,
    pub account: AccountView,
}

/* the folder stays on disk; this says where */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovedAccount {
    pub environment_id: EnvironmentId,
    pub account_id: AccountId,
    pub folder: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_three_native_agents_have_a_config_variable() {
        assert_eq!(config_env_var(Harness::Claude), Some("CLAUDE_CONFIG_DIR"));
        assert_eq!(config_env_var(Harness::Codex), Some("CODEX_HOME"));
        assert_eq!(config_env_var(Harness::Pi), Some("PI_CODING_AGENT_DIR"));
        assert_eq!(config_env_var(Harness::Cursor), Some("CURSOR_CONFIG_DIR"));
        assert_eq!(config_env_var(Harness::Opencode), None);
        assert_eq!(config_env_var(Harness::Acp), None);
        assert_eq!(config_env_var(Harness::Fake), None);
    }
}
