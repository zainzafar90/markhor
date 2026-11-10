use markhor_contract::agent_commands::AgentCommandsReply;
use markhor_contract::folder_files::FolderFiles;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::queue_edit::EditCommand;
use markhor_contract::write::OkReply;

use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_routes::chat_path;
use crate::wire::wire_transport::{Transport, call, post_json};

pub async fn agent_commands(
    transport: &Transport,
    id: ConversationId,
) -> ApiResult<AgentCommandsReply> {
    call(transport, Request::get(chat_path(id, "agent-commands"))).await
}

pub async fn folder_files(transport: &Transport, id: ConversationId) -> ApiResult<FolderFiles> {
    call(transport, Request::get(chat_path(id, "files"))).await
}

pub async fn edit_queued(
    transport: &Transport,
    id: CommandId,
    body: &EditCommand,
) -> ApiResult<OkReply> {
    post_json(transport, format!("/v1/commands/{id}/edit"), body).await
}

#[cfg(test)]
#[path = "wire-api-suggest-tests.rs"]
mod tests;
