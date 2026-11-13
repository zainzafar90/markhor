use markhor_contract::reply::ErrorCode;

use crate::git::command::ToolError;
use crate::git::failure::{Failure, classify};
use crate::op_error::OpError;

pub const SIGN_IN: &str = "This server isn't signed in to GitHub. Run `gh auth login` on the server (or add an SSH key), then try again.";

/* GitHub hides private repos as not found */
fn needs_sign_in(text: &str) -> bool {
    classify("clone", text, false) == Failure::Auth
        || text.to_lowercase().contains("repository not found")
}

/* stderr is already redacted */
pub fn clone_refusal(error: ToolError) -> OpError {
    match error {
        ToolError::Failed(text) if needs_sign_in(&text) => {
            OpError::rejected(ErrorCode::CloneAuthNeeded, SIGN_IN).with_detail(text)
        }
        other => other.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(text: &str) -> ErrorCode {
        clone_refusal(ToolError::Failed(text.to_owned())).code()
    }

    #[test]
    fn sign_in_problems_get_the_fixed_message() {
        for text in [
            "git clone failed: fatal: Authentication failed for 'https://github.com/z/r.git/'",
            "git clone failed: fatal: could not read Username for 'https://github.com': terminal prompts disabled",
            "git clone failed: git@github.com: Permission denied (publickey).",
            "git clone failed: remote: Repository not found.\nfatal: repository 'https://github.com/z/p.git/' not found",
        ] {
            assert_eq!(code(text), ErrorCode::CloneAuthNeeded, "{text}");
        }

        let refused = clone_refusal(ToolError::Failed("Authentication failed".to_owned()));

        assert_eq!(refused.to_string(), SIGN_IN);
    }

    #[test]
    fn other_failures_stay_git_errors() {
        assert_eq!(
            code("git clone failed: fatal: unable to access: Connection refused"),
            ErrorCode::GitFailed
        );
        assert_eq!(
            clone_refusal(ToolError::Timeout("git clone".to_owned())).code(),
            ErrorCode::GitTimeout
        );
    }
}
