//! Submitted command envelope, validation and the server-side fingerprint.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::model::IntakeError;

/// Version tag mixed into every fingerprint so a future field-set change can
/// never collide with commands fingerprinted under this definition.
pub const FINGERPRINT_VERSION: &str = "zenro.submit.v1";
pub const MAX_TEXT_BYTES: usize = 32 * 1024;
pub const MAX_ID_BYTES: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandKind {
    QueueNext,
    Steer,
    Interrupt,
}

impl CommandKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::QueueNext => "queue_next",
            Self::Steer => "steer",
            Self::Interrupt => "interrupt",
        }
    }
}

/// Explicit per-command settings the user chose. Absent means "use the
/// conversation default at acceptance time".
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overrides {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_policy_ref: Option<String>,
}

/// Wire body of `POST /v1/conversations/:id/commands`. Fields outside the
/// fingerprint are observation/transport metadata and may differ on retry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Submission {
    pub command_id: String,
    pub kind: CommandKind,
    pub text: String,
    #[serde(default)]
    pub settings: Overrides,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_conversation_revision: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_run_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_timestamp: Option<String>,
    /// Precondition, not intent: refuse (before any replay or append) unless
    /// this server is that environment. Excluded from the fingerprint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_environment_id: Option<String>,
}

impl Submission {
    pub fn queue_next(command_id: &str, text: &str) -> Self {
        Self {
            command_id: command_id.into(),
            kind: CommandKind::QueueNext,
            text: text.into(),
            settings: Overrides::default(),
            conversation_id: None,
            expected_conversation_revision: None,
            expected_run_id: None,
            payload_hash: None,
            device_id: None,
            client_timestamp: None,
            expected_environment_id: None,
        }
    }

    /// Shape checks that do not depend on stored state.
    pub fn validate(&self, conversation_id: &str) -> Result<(), IntakeError> {
        check_id("command_id", &self.command_id)?;
        check_id("conversation_id", conversation_id)?;
        if let Some(env) = &self.expected_environment_id {
            check_id("expected_environment_id", env)?;
        }
        if let Some(body_conv) = &self.conversation_id
            && body_conv != conversation_id
        {
            return Err(IntakeError::Invalid(
                "conversation_id does not match path".into(),
            ));
        }
        if self.text.trim().is_empty() {
            return Err(IntakeError::Invalid("text must not be empty".into()));
        }
        if self.text.len() > MAX_TEXT_BYTES {
            return Err(IntakeError::Invalid("text exceeds 32 KiB".into()));
        }
        for (name, value) in [
            ("settings.model", &self.settings.model),
            (
                "settings.permission_policy_ref",
                &self.settings.permission_policy_ref,
            ),
        ] {
            if let Some(v) = value {
                check_id(name, v)?;
            }
        }
        if let Some(rev) = self.expected_conversation_revision
            && rev < 0
        {
            return Err(IntakeError::Invalid(
                "expected_conversation_revision < 0".into(),
            ));
        }
        if let Some(claimed) = &self.payload_hash
            && *claimed != self.fingerprint(conversation_id)
        {
            return Err(IntakeError::Invalid(
                "payload_hash does not match server fingerprint".into(),
            ));
        }
        Ok(())
    }

    /// SHA-256 over a fixed-order JSON array of the submitted intent only:
    /// version, conversation, kind, exact text bytes and explicit overrides.
    /// Defaults are deliberately excluded so the identity is stable even if
    /// defaults change between the original request and a retry.
    pub fn fingerprint(&self, conversation_id: &str) -> String {
        let canonical = serde_json::json!([
            FINGERPRINT_VERSION,
            conversation_id,
            self.kind.as_str(),
            self.text,
            self.settings.model,
            self.settings.permission_policy_ref,
        ]);
        let digest = Sha256::digest(canonical.to_string().as_bytes());
        digest.iter().map(|b| format!("{b:02x}")).collect()
    }
}

fn check_id(name: &str, value: &str) -> Result<(), IntakeError> {
    let ok = !value.is_empty()
        && value.len() <= MAX_ID_BYTES
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:/".contains(&b));
    if ok {
        Ok(())
    } else {
        Err(IntakeError::Invalid(format!(
            "{name} must be 1-128 chars of [A-Za-z0-9-_.:/]"
        )))
    }
}
