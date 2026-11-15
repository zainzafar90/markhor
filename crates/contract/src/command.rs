use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::harness::Harness;
use crate::ids::{AttachmentId, CommandId, ConversationId, EnvironmentId, Revision, RunId, Seq};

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
    /* uploaded first; the send carries ids only */
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<AttachmentId>,
    /* the model cannot see images: send paths */
    #[serde(default, skip_serializing_if = "is_false")]
    pub images_as_files: bool,
    /* send this one without the idle compaction */
    #[serde(default, skip_serializing_if = "is_false")]
    pub skip_idle_compaction: bool,
    /* failed command this send retries */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_of: Option<CommandId>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl SubmitCommand {
    /* text-only commands keep their v1 fingerprint */
    pub fn fingerprint(&self, conversation_id: ConversationId) -> String {
        let mut canonical = canonical(
            conversation_id,
            self.kind,
            &self.text,
            self.settings.model.as_deref(),
            self.expected_run_id,
        );

        if !self.attachments.is_empty() || self.images_as_files {
            canonical.push(serde_json::json!(self.attachments));
            canonical.push(serde_json::json!(self.images_as_files));
        }

        digest(&canonical)
    }
}

pub fn fingerprint(
    conversation_id: ConversationId,
    kind: CommandKind,
    text: &str,
    model: Option<&str>,
    expected_run_id: Option<RunId>,
) -> String {
    digest(&canonical(
        conversation_id,
        kind,
        text,
        model,
        expected_run_id,
    ))
}

fn canonical(
    conversation_id: ConversationId,
    kind: CommandKind,
    text: &str,
    model: Option<&str>,
    expected_run_id: Option<RunId>,
) -> Vec<serde_json::Value> {
    vec![
        serde_json::json!("markhor.cmd.v1"),
        serde_json::json!(conversation_id),
        serde_json::json!(kind.as_str()),
        serde_json::json!(text),
        serde_json::json!(model),
        serde_json::json!(expected_run_id),
    ]
}

fn digest(canonical: &[serde_json::Value]) -> String {
    let digest = Sha256::digest(serde_json::Value::from(canonical).to_string().as_bytes());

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
    /* a stored steer the agent has not taken */
    Steering,
    /* the agent took the steer into its turn */
    Delivered,
}

impl CommandStatus {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Failed | Self::Interrupted | Self::Cancelled | Self::Delivered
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
