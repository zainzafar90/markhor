use markhor_contract::git::DiffReply;
use markhor_contract::ids::ConversationId;

use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_routes::chat_path;
use crate::wire::wire_transport::{Transport, call};

/* patches come inline, already capped by the server */
pub async fn diff(transport: &Transport, id: ConversationId) -> ApiResult<DiffReply> {
    call(transport, Request::get(chat_path(id, "diff"))).await
}
