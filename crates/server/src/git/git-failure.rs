use markhor_contract::reply::ErrorCode;

use crate::git::redact::redact;
use crate::op_error::OpError;

const TAIL_LINES: usize = 40;
const LINE_CHARS: usize = 500;

const AUTH: &[&str] = &[
    "authentication failed",
    "could not read username",
    "could not read password",
    "permission denied (publickey",
    "terminal prompts disabled",
    "invalid username or password",
    "support for password authentication was removed",
    "requested url returned error: 401",
    "requested url returned error: 403",
    "bad credentials",
];
const IDENTITY: &[&str] = &[
    "please tell me who you are",
    "unable to auto-detect email address",
    "empty ident name",
    "author identity unknown",
    "auto-detection is disabled",
    "no name was given",
    "no email was given",
];
const HOOK: &[&str] = &["hook declined", "hook exited", "hook failed", "hook script"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Auth,
    Identity,
    Rejected,
    Hook,
    Other,
}

/* hook_ran: the verb has a hook installed */
pub fn classify(verb: &str, text: &str, hook_ran: bool) -> Failure {
    let text = text.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|needle| text.contains(needle));

    if has(AUTH) {
        return Failure::Auth;
    }

    if has(IDENTITY) {
        return Failure::Identity;
    }

    if verb == "push" && (text.contains("[rejected]") || text.contains("non-fast-forward")) {
        return Failure::Rejected;
    }

    if has(HOOK) || (hook_ran && (verb == "commit" || verb == "push")) {
        return Failure::Hook;
    }

    Failure::Other
}

/* the last lines of stdout then stderr, credentials out */
pub fn tail(stdout: &str, stderr: &str) -> String {
    let stdout = redact(stdout);
    let stderr = redact(stderr);
    let lines: Vec<&str> = stdout.lines().chain(stderr.lines()).collect();
    let from = lines.len().saturating_sub(TAIL_LINES);

    lines[from..]
        .iter()
        .map(|line| line.chars().take(LINE_CHARS).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/* fixed sentences; raw output only ever goes in detail */
pub fn refusal(tool: &str, verb: &str, failure: Failure, detail: String) -> OpError {
    let error = match failure {
        Failure::Auth => OpError::rejected(
            ErrorCode::GitAuthFailed,
            "git was refused for credentials on this machine",
        ),
        Failure::Identity => OpError::rejected(
            ErrorCode::GitIdentityMissing,
            "git has no user.name or user.email on this machine",
        ),
        Failure::Rejected => OpError::rejected(
            ErrorCode::PushRejected,
            "the remote has commits this branch lacks; pull or rebase first",
        ),
        Failure::Hook => OpError::rejected(
            ErrorCode::HookFailed,
            format!("a git hook stopped the {verb}"),
        ),
        Failure::Other => OpError::rejected(ErrorCode::GitFailed, format!("{tool} {verb} failed")),
    };

    if detail.trim().is_empty() {
        return error;
    }

    error.with_detail(detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_refusals_are_auth_not_other() {
        for text in [
            "fatal: Authentication failed for 'https://github.com/z/r.git/'",
            "fatal: could not read Username for 'https://github.com': terminal prompts disabled",
            "git@github.com: Permission denied (publickey).",
        ] {
            assert_eq!(classify("push", text, false), Failure::Auth, "{text}");
        }
    }

    #[test]
    fn a_missing_identity_is_named() {
        let text = "Author identity unknown\n*** Please tell me who you are.";

        assert_eq!(classify("commit", text, false), Failure::Identity);
    }

    #[test]
    fn config_only_identity_mode_also_reads_as_missing() {
        let text = "fatal: no name was given and auto-detection is disabled";

        assert_eq!(classify("commit", text, false), Failure::Identity);
    }

    #[test]
    fn a_commit_that_fails_with_a_hook_installed_is_a_hook_failure() {
        assert_eq!(classify("commit", "lint failed", true), Failure::Hook);
        assert_eq!(classify("commit", "lint failed", false), Failure::Other);
        assert_eq!(classify("fetch", "lint failed", true), Failure::Other);
    }

    #[test]
    fn a_remote_hook_decline_is_a_hook_failure() {
        let text = " ! [remote rejected] main -> main (pre-receive hook declined)";

        assert_eq!(classify("push", text, false), Failure::Hook);
    }

    #[test]
    fn a_plain_non_fast_forward_stays_push_rejected() {
        let text = " ! [rejected] main -> main (fetch first)";

        assert_eq!(classify("push", text, false), Failure::Rejected);
    }

    #[test]
    fn the_tail_keeps_the_last_forty_lines_and_drops_credentials() {
        let stdout: String = (0..50).map(|n| format!("line {n}\n")).collect();
        let stderr = "see https://zain:ghp_secret@github.com/z/r.git";
        let text = tail(&stdout, stderr);

        assert_eq!(text.lines().count(), 40);
        assert!(text.starts_with("line 11"), "{text}");
        assert!(!text.contains("ghp_secret"), "{text}");
    }

    #[test]
    fn long_lines_are_cut() {
        let text = tail(&"x".repeat(900), "");

        assert_eq!(text.chars().count(), LINE_CHARS);
    }

    #[test]
    fn credentials_crossing_the_line_cutoff_are_redacted_in_both_streams() {
        let output = format!("https://name:{}@host.invalid/repo", "password".repeat(100));

        for text in [tail(&output, ""), tail("", &output)] {
            assert_eq!(text, "https://host.invalid/repo");
            assert!(!text.contains("password"));
        }
    }
}
