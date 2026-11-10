use markhor_contract::folder_files::{FileText, FolderFiles};
use markhor_contract::ids::ConversationId;

use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_routes::{chat_path, query_string};
use crate::wire::wire_transport::{Transport, call};

/* one flat list; the server caches it briefly */
pub async fn files(transport: &Transport, id: ConversationId) -> ApiResult<FolderFiles> {
    call(transport, Request::get(chat_path(id, "files"))).await
}

pub async fn file(transport: &Transport, id: ConversationId, path: &str) -> ApiResult<FileText> {
    let query = query_string(&[("path", Some(path.to_owned()))]);

    call(
        transport,
        Request::get(chat_path(id, &format!("file{query}"))),
    )
    .await
}
