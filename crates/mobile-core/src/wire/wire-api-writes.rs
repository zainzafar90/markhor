use zenro_contract::command::SubmitCommand;
use zenro_contract::conversation_marks::{MarkChange, MarksReply};
use zenro_contract::ids::{ApprovalId, ConversationId, QuestionId};
use zenro_contract::question::{QuestionAnswerBody, QuestionReply};
use zenro_contract::reply::AcceptedReply;
use zenro_contract::write::{ApprovalDecisionBody, ApprovalReply, Decision};

use crate::wire::wire_result::ApiResult;
use crate::wire::wire_routes::chat_path;
use crate::wire::wire_transport::{Transport, post_json};

/* never auto-retried: no dedupe contract */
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

/* the command id dedupes, so a retry is safe */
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
