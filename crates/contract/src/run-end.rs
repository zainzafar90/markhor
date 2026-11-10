use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    RateLimit,
    UsageLimit,
    Overloaded,
    SignedOut,
    ContextFull,
    Aborted,
}

impl EndReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RateLimit => "rate_limit",
            Self::UsageLimit => "usage_limit",
            Self::Overloaded => "overloaded",
            Self::SignedOut => "signed_out",
            Self::ContextFull => "context_full",
            Self::Aborted => "aborted",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeKind {
    /* a fresh native session replaced a lost one */
    ContextLost,
    Retrying,
    /* silent a long while; the run continues */
    Stalled,
    /* the agent's own compaction did not finish */
    CompactionFailed,
    /* Allow could not be sent: no allow option */
    ApprovalRefused,
    /* the loop bound or a refusal stopped it */
    AutoResumeStopped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunNotice {
    pub kind: NoticeKind,
    pub text: String,
}

pub const CONTEXT_LOST_TEXT: &str = "The agent's earlier session could not be restored, so this turn started fresh without the earlier context.";

pub const IMPORTED_CONTEXT_LOST_TEXT: &str = "The imported session could not be restored, so this turn started fresh. The agent no longer remembers the imported history.";

impl RunNotice {
    pub fn context_lost() -> Self {
        Self {
            kind: NoticeKind::ContextLost,
            text: CONTEXT_LOST_TEXT.to_owned(),
        }
    }

    pub fn stalled(text: impl Into<String>) -> Self {
        Self {
            kind: NoticeKind::Stalled,
            text: text.into(),
        }
    }

    pub fn approval_refused(text: impl Into<String>) -> Self {
        Self {
            kind: NoticeKind::ApprovalRefused,
            text: text.into(),
        }
    }

    pub fn compaction_failed(text: impl Into<String>) -> Self {
        Self {
            kind: NoticeKind::CompactionFailed,
            text: text.into(),
        }
    }

    pub fn retrying(text: impl Into<String>) -> Self {
        Self {
            kind: NoticeKind::Retrying,
            text: text.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stalled_notice_has_its_own_wire_name() {
        let wire = serde_json::to_value(RunNotice::stalled("quiet").kind).unwrap_or_default();

        assert_eq!(wire, "stalled");
    }

    #[test]
    fn a_failed_compaction_has_its_own_wire_name() {
        let wire = serde_json::to_value(RunNotice::compaction_failed("no").kind);

        assert_eq!(wire.unwrap_or_default(), "compaction_failed");
    }

    #[test]
    fn a_refused_approval_has_its_own_wire_name() {
        let wire = serde_json::to_value(RunNotice::approval_refused("no").kind);

        assert_eq!(wire.unwrap_or_default(), "approval_refused");
    }

    #[test]
    fn reasons_serialize_as_their_wire_names() {
        for reason in [
            EndReason::RateLimit,
            EndReason::UsageLimit,
            EndReason::Overloaded,
            EndReason::SignedOut,
            EndReason::ContextFull,
            EndReason::Aborted,
        ] {
            let wire = serde_json::to_value(reason).unwrap_or_default();

            assert_eq!(wire, reason.as_str());
        }
    }
}
