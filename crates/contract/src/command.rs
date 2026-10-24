use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::harness::Harness;
use crate::ids::{CommandId, ConversationId, EnvironmentId, Revision, RunId, Seq};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandKind {
    QueueNext,
    Interrupt,
    Steer,
}

impl CommandKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::QueueNext => "queue_next",
            Self::Interrupt => "interrupt",
            Self::Steer => "steer",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandSettings {
    pub model: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubmitCommand {
    pub command_id: CommandId,
    pub kind: CommandKind,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub settings: CommandSettings,
    #[serde(default)]
    pub expected_run_id: Option<RunId>,
    #[serde(default)]
    pub expected_environment_id: Option<EnvironmentId>,
}

impl SubmitCommand {
    pub fn fingerprint(&self, conversation_id: ConversationId) -> String {
        fingerprint(
            conversation_id,
            self.kind,
            &self.text,
            self.settings.model.as_deref(),
            self.expected_run_id,
        )
    }
}

pub fn fingerprint(
    conversation_id: ConversationId,
    kind: CommandKind,
    text: &str,
    model: Option<&str>,
    expected_run_id: Option<RunId>,
) -> String {
    let canonical = serde_json::json!([
        "zenro.cmd.v1",
        conversation_id,
        kind.as_str(),
        text,
        model,
        expected_run_id,
    ]);

    let digest = Sha256::digest(canonical.to_string().as_bytes());

    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandStatus {
    Queued,
    Dispatching,
    Running,
    Completed,
    Failed,
    Interrupted,
    DispatchUnknown,
    Cancelled,
}

impl CommandStatus {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Failed | Self::Interrupted | Self::Cancelled
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub command_id: CommandId,
    pub conversation_id: ConversationId,
    pub kind: CommandKind,
    pub fingerprint: String,
    pub queue_position: u64,
    pub seq: Seq,
    pub revision: Revision,
    pub accepted_at: String,
    pub settings_snapshot: SettingsSnapshot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsSnapshot {
    pub harness: Harness,
    pub model: String,
    pub cwd: String,
}
