use markhor_contract::adapter::TurnRequest;

use super::{Advance, Session, reject};
use crate::wire::{request_line, thread_line};

pub const UNARCHIVE_ID: u64 = 7;

/* Codex's own wording, never a bare "not found" */
pub fn thread_missing(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();

    lower.starts_with("thread not found:") || lower.contains("no rollout")
}

/* gone for good; OS trouble may pass */
fn rollout_lost(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    let says = |needles: &[&str]| needles.iter().any(|needle| lower.contains(needle));

    if says(&[
        "thread not found",
        "session not found",
        "conversation not found",
    ]) {
        return true;
    }

    if !says(&["failed to read thread", "rollout at"]) || says(&TRANSIENT) {
        return thread_missing(error);
    }

    lower.contains("is empty") || says(&UNREADABLE)
}

const TRANSIENT: [&str; 6] = [
    "os error",
    "permission denied",
    "locked",
    "busy",
    "too many open files",
    "timed out",
];
const UNREADABLE: [&str; 5] = [
    "valid utf-8",
    "failed to parse",
    "parse error",
    "eof while parsing",
    "invalid json",
];

impl Session {
    /* archived: unarchive once; lost: one fresh thread */
    pub(super) fn resume_failed(&mut self, error: String) -> Advance {
        /* a cut never falls back to a fresh thread */
        if self.request.cut.is_some() {
            return reject(format!("codex thread/fork failed: {error}"));
        }

        if error.contains("is archived") && !self.unarchived {
            self.unarchived = true;

            let params = serde_json::json!({ "threadId": self.request.native_session_id.0 });

            return Advance::OpenThread(vec![request_line(
                UNARCHIVE_ID,
                "thread/unarchive",
                params,
            )]);
        }

        if !rollout_lost(&error) || self.compacts() {
            return reject(format!("codex thread/resume failed: {error}"));
        }

        tracing::warn!(%error, "codex thread is gone; starting a fresh one");
        self.fresh = true;

        let fresh = TurnRequest {
            resume: false,
            ..self.request.clone()
        };

        Advance::OpenThread(vec![thread_line(&fresh, None)])
    }

    /* the same resume line as the first try */
    pub(super) fn resume_again(&self) -> Advance {
        let reset = self
            .model
            .as_deref()
            .filter(|_| self.request.model.is_none());

        Advance::OpenThread(vec![thread_line(&self.request, reset)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unrecoverable_rollouts_count_as_lost() {
        assert!(rollout_lost("no rollout found for thread id x"));
        assert!(rollout_lost("thread not found: x"));
        assert!(rollout_lost(
            "failed to read thread x: rollout at /p is empty"
        ));
        assert!(rollout_lost(
            "failed to read thread x: failed to parse line 3"
        ));
        assert!(!rollout_lost(
            "failed to read thread x: permission denied (os error 13)"
        ));
        assert!(!rollout_lost("file not found"));
        assert!(!thread_missing("failed to open state db: entity not found"));
    }
}
