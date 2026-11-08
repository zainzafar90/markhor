use markhor_contract::command::SubmitCommand;
use markhor_contract::conversation_marks::{MarkChange, MarksReply};
use markhor_contract::ids::{ApprovalId, CommandId, ConversationId, QuestionId};
use markhor_contract::project::{OpenProject, ProjectReply};
use markhor_contract::question::{QuestionAnswerBody, QuestionReply};
use markhor_contract::reply::AcceptedReply;
use markhor_contract::write::{
    AbandonReply, ApprovalDecisionBody, ApprovalReply, ArchiveConversation, ArchiveReply,
    ConversationCreatedReply, CreateConversation, Decision, SendAgainReply,
};

use crate::wire::wire_result::ApiResult;
use crate::wire::wire_routes::chat_path;
use crate::wire::wire_transport::{Transport, post_json};

pub async fn decide_approval(
    transport: &Transport,
    id: ApprovalId,
    decision: Decision,
) -> ApiResult<ApprovalReply> {
    let path = format!("/v1/approvals/{id}/decision");

    post_json(transport, path, &ApprovalDecisionBody { decision }).await
}

pub async fn answer_question(
    transport: &Transport,
    id: QuestionId,
    body: &QuestionAnswerBody,
) -> ApiResult<QuestionReply> {
    post_json(transport, format!("/v1/questions/{id}/answer"), body).await
}

pub async fn submit_command(
    transport: &Transport,
    id: ConversationId,
    body: &SubmitCommand,
) -> ApiResult<AcceptedReply> {
    post_json(transport, chat_path(id, "commands"), body).await
}

pub async fn mark(
    transport: &Transport,
    id: ConversationId,
    change: &MarkChange,
) -> ApiResult<MarksReply> {
    post_json(transport, chat_path(id, "marks"), change).await
}

/* server refuses this id from now on */
pub async fn abandon_command(
    transport: &Transport,
    chat: ConversationId,
    id: CommandId,
) -> ApiResult<AbandonReply> {
    let path = chat_path(chat, &format!("commands/{id}/abandon"));

    post_json(transport, path, &serde_json::json!({})).await
}

/* idempotent; an unknown chat is a 404 */
pub async fn archive_chat(transport: &Transport, chat: ConversationId) -> ApiResult<ArchiveReply> {
    let body = ArchiveConversation {
        remove_worktree: false,
    };

    post_json(transport, chat_path(chat, "archive"), &body).await
}

/* one transaction; repeats return the same new id */
pub async fn send_again(transport: &Transport, id: CommandId) -> ApiResult<SendAgainReply> {
    let path = format!("/v1/commands/{id}/send-again");

    post_json(transport, path, &serde_json::json!({})).await
}

/* idempotent by conversation id; retries replay the chat */
pub async fn create_conversation(
    transport: &Transport,
    body: &CreateConversation,
) -> ApiResult<ConversationCreatedReply> {
    post_json(transport, "/v1/conversations".into(), body).await
}

pub async fn open_project(transport: &Transport, body: &OpenProject) -> ApiResult<ProjectReply> {
    post_json(transport, "/v1/projects/open".to_owned(), body).await
}
