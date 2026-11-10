use std::sync::Arc;

use markhor_contract::git_action::{GitActionReply, GitCommitBody, GitPushBody};
use markhor_contract::ids::ConversationId;

use crate::diff::diff_git_outcome::{GitAnswer, GitOutcome, flags, outcome};
use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_routes::chat_path;
use crate::wire::wire_transport::{Transport, post_json};

/* the server's own cap, in characters */
pub const MESSAGE_CAP: usize = 10_000;

pub fn commit_message(text: &str) -> Result<String, CoreError> {
    let message = text.trim();

    if message.is_empty() {
        return Err(CoreError::invalid("the commit message is empty"));
    }

    if message.contains('\0') || message.chars().nth(MESSAGE_CAP).is_some() {
        return Err(CoreError::invalid("the commit message is not valid"));
    }

    Ok(message.to_owned())
}

async fn commit(
    transport: &Transport,
    id: ConversationId,
    message: String,
    answer: GitAnswer,
) -> ApiResult<GitActionReply> {
    let (confirmed, branch_off) = flags(answer);
    let body = GitCommitBody {
        message: Some(message),
        files: None,
        confirmed,
        branch_off,
    };

    post_json(transport, chat_path(id, "git/commit"), &body).await
}

async fn push(
    transport: &Transport,
    id: ConversationId,
    answer: GitAnswer,
) -> ApiResult<GitActionReply> {
    let (confirmed, branch_off) = flags(answer);
    let body = GitPushBody {
        confirmed,
        branch_off,
    };

    post_json(transport, chat_path(id, "git/push"), &body).await
}

impl Session {
    async fn git_commit(
        self: &Arc<Self>,
        chat: &str,
        message: String,
        answer: GitAnswer,
        ticket: Option<&str>,
    ) -> Result<GitOutcome, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;

        let result = outcome(commit(&transport, id, message, answer).await);

        self.guard(&transport, result)
    }

    async fn git_push(
        self: &Arc<Self>,
        chat: &str,
        answer: GitAnswer,
        ticket: Option<&str>,
    ) -> Result<GitOutcome, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;

        let result = outcome(push(&transport, id, answer).await);

        self.guard(&transport, result)
    }
}

#[uniffi::export]
impl MarkhorClient {
    /* commits every change; NeedsConfirm on the default branch */
    pub async fn chat_commit_all(
        &self,
        conversation_id: String,
        message: String,
        answer: GitAnswer,
        ticket: Option<String>,
    ) -> Result<GitOutcome, CoreError> {
        let session = self.session.clone();
        let message = commit_message(&message)?;

        self.run(async move {
            session
                .git_commit(&conversation_id, message, answer, ticket.as_deref())
                .await
        })
        .await
    }

    /* Nothing means nothing to push */
    pub async fn chat_push(
        &self,
        conversation_id: String,
        answer: GitAnswer,
        ticket: Option<String>,
    ) -> Result<GitOutcome, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .git_push(&conversation_id, answer, ticket.as_deref())
                .await
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_message_is_refused() {
        assert!(commit_message("  \n ").is_err());
    }

    #[test]
    fn message_is_trimmed() {
        assert_eq!(commit_message("  fix it \n").unwrap(), "fix it");
    }

    #[test]
    fn nul_and_oversize_are_refused() {
        assert!(commit_message("a\0b").is_err());
        assert!(commit_message(&"x".repeat(MESSAGE_CAP + 1)).is_err());
        assert!(commit_message(&"x".repeat(MESSAGE_CAP)).is_ok());
    }
}
