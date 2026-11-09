use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::attachment::{AttachmentStatus, NewAttachment};
use markhor_contract::block::user_block_id;
use markhor_contract::chat_settings::{ChatSettings, ChatSettingsReply};
use markhor_contract::event::ResolveAction;
use markhor_contract::handoff::{HandoffPreview, SwitchAgentReply, SwitchAgentRequest};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{AttachmentId, BlobId, CommandId, ConversationId, ProjectId};
use markhor_contract::model_list::ModelsReply;
use markhor_contract::queue_edit::SteerQueued;
use markhor_contract::reply::ErrorReply;
use markhor_contract::write::{OkReply, ResolveCommand};

use crate::wire::wire_request::Request;
use crate::wire::wire_result::{ApiResult, Failure, decode_reply};
use crate::wire::wire_routes::{chat_path, query_string};
use crate::wire::wire_transport::{Transport, call, post_json};

pub async fn blocks_before(
    transport: &Transport,
    id: ConversationId,
    limit: u32,
    before: Option<u64>,
) -> ApiResult<markhor_contract::block::BlockPage> {
    let query = query_string(&[
        ("limit", Some(limit.to_string())),
        ("before", before.map(|value| value.to_string())),
    ]);

    call(
        transport,
        Request::get(chat_path(id, &format!("blocks{query}"))),
    )
    .await
}

/* one request; prompt may predate loaded pages */
pub async fn prompt_block(
    transport: &Transport,
    id: ConversationId,
    command: CommandId,
) -> ApiResult<markhor_contract::block::Block> {
    let block = user_block_id(command);

    call(
        transport,
        Request::get(chat_path(id, &format!("blocks/{}", block.0))),
    )
    .await
}

/* blobs are opaque text, not contract JSON */
pub async fn blob_text(transport: &Transport, blob: &BlobId) -> ApiResult<String> {
    let reply = transport
        .send(&Request::get(format!("/v1/blobs/{}", blob.0)))
        .await
        .map_err(Failure::unknown)?;

    if (200..300).contains(&reply.status) {
        return Ok(reply.body);
    }

    decode_reply::<ErrorReply>(&reply).and_then(|_| Err(Failure::unknown("blob read failed")))
}

/* every agent this server runs */
pub async fn all_models(transport: &Transport) -> ApiResult<ModelsReply> {
    call(transport, Request::get("/v1/models".to_owned())).await
}

/* project: OpenCode lists per folder */
pub async fn models(
    transport: &Transport,
    harness: Harness,
    project: Option<ProjectId>,
) -> ApiResult<ModelsReply> {
    let query = query_string(&[
        ("harness", Some(harness.as_str().to_owned())),
        ("project", project.map(|id| id.to_string())),
    ]);

    call(transport, Request::get(format!("/v1/models{query}"))).await
}

/* one ACP agent's own list */
pub async fn acp_models(transport: &Transport, agent: &AcpAgentId) -> ApiResult<ModelsReply> {
    let query = query_string(&[("acp_agent", Some(agent.to_string()))]);

    call(transport, Request::get(format!("/v1/models{query}"))).await
}

pub async fn change_settings(
    transport: &Transport,
    id: ConversationId,
    body: &ChatSettings,
) -> ApiResult<ChatSettingsReply> {
    post_json(transport, chat_path(id, "settings"), body).await
}

pub async fn switch_agent(
    transport: &Transport,
    id: ConversationId,
    body: &SwitchAgentRequest,
) -> ApiResult<SwitchAgentReply> {
    post_json(transport, chat_path(id, "agent"), body).await
}

pub async fn handoff(transport: &Transport, id: ConversationId) -> ApiResult<HandoffPreview> {
    call(transport, Request::get(chat_path(id, "handoff"))).await
}

pub async fn resolve_command(
    transport: &Transport,
    id: CommandId,
    action: ResolveAction,
) -> ApiResult<OkReply> {
    let path = format!("/v1/commands/{id}/resolve");

    post_json(transport, path, &ResolveCommand { action }).await
}

pub async fn steer_queued(
    transport: &Transport,
    id: CommandId,
    body: &SteerQueued,
) -> ApiResult<OkReply> {
    post_json(transport, format!("/v1/commands/{id}/steer"), body).await
}

pub async fn create_attachment(
    transport: &Transport,
    chat: ConversationId,
    body: &NewAttachment,
) -> ApiResult<AttachmentStatus> {
    post_json(transport, chat_path(chat, "attachments"), body).await
}

pub async fn put_chunk(
    transport: &Transport,
    id: AttachmentId,
    offset: u64,
    chunk: Vec<u8>,
) -> ApiResult<AttachmentStatus> {
    let query = query_string(&[("offset", Some(offset.to_string()))]);

    call(
        transport,
        Request::put_bytes(format!("/v1/attachments/{id}/content{query}"), chunk),
    )
    .await
}

pub async fn attachment_status(
    transport: &Transport,
    id: AttachmentId,
) -> ApiResult<AttachmentStatus> {
    call(transport, Request::get(format!("/v1/attachments/{id}"))).await
}

pub async fn remove_attachment(transport: &Transport, id: AttachmentId) -> ApiResult<OkReply> {
    post_json(
        transport,
        format!("/v1/attachments/{id}/remove"),
        &serde_json::json!({}),
    )
    .await
}
