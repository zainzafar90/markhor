use std::sync::Arc;

use markhor_contract::git_action::{GitActionReply, GitCommitBody, GitPushBody};
use markhor_contract::ids::ConversationId;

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
) -> ApiResult<GitActionReply> {
    let body = GitCommitBody {
        message: Some(message),
        files: None,
        confirmed: false,
        branch_off: false,
    };

    post_json(transport, chat_path(id, "git/commit"), &body).await
}

async fn push(transport: &Transport, id: ConversationId) -> ApiResult<GitActionReply> {
    let body = GitPushBody {
        confirmed: false,
        branch_off: false,
    };

    post_json(transport, chat_path(id, "git/push"), &body).await
}

impl Session {
    async fn git_commit(
        self: &Arc<Self>,
        chat: &str,
        message: String,
        ticket: Option<&str>,
    ) -> Result<bool, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;

        self.guard(&transport, commit(&transport, id, message).await)
            .map(|reply| reply.done)
    }

    async fn git_push(
        self: &Arc<Self>,
        chat: &str,
        ticket: Option<&str>,
    ) -> Result<bool, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;

        self.guard(&transport, push(&transport, id).await)
            .map(|reply| reply.done)
    }
}

#[uniffi::export]
impl MarkhorClient {
    /* commits every change; false means nothing to commit */
    pub async fn chat_commit_all(
        &self,
        conversation_id: String,
        message: String,
        ticket: Option<String>,
    ) -> Result<bool, CoreError> {
        let session = self.session.clone();
        let message = commit_message(&message)?;

        self.run(async move {
            session
                .git_commit(&conversation_id, message, ticket.as_deref())
                .await
        })
        .await
    }

    /* false means nothing to push */
    pub async fn chat_push(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<bool, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.git_push(&conversation_id, ticket.as_deref()).await })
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
