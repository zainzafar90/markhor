use markhor_contract::ids::ConversationId;
use serde::{Deserialize, Serialize};

use crate::wire::wire_result::{ApiResult, Failure};
use crate::wire::wire_routes::chat_path;
use crate::wire::wire_transport::{Transport, post_json};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PageReply {
    pub link_id: String,
    pub url: String,
    pub title: String,
    pub size: u64,
    pub expires_in_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RenewReply {
    pub expires_in_secs: u64,
}

#[derive(Serialize)]
struct OpenBody<'a> {
    path: &'a str,
}

pub(crate) fn safe_link_id(link_id: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';

    !link_id.is_empty() && link_id.len() <= 128 && link_id.bytes().all(plain)
}

/* mints a short-lived link for one file */
pub async fn open_page(
    transport: &Transport,
    id: ConversationId,
    path: &str,
) -> ApiResult<PageReply> {
    post_json(transport, chat_path(id, "pages"), &OpenBody { path }).await
}

pub async fn renew_page(transport: &Transport, link_id: &str) -> ApiResult<RenewReply> {
    if !safe_link_id(link_id) {
        return Err(Failure::unknown("the page link id is not valid"));
    }

    post_json(
        transport,
        format!("/v1/pages/{link_id}/renew"),
        &serde_json::json!({}),
    )
    .await
}
