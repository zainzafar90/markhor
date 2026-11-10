use markhor_contract::write::OkReply;

use crate::wire::wire_result::ApiResult;
use crate::wire::wire_transport::{Transport, post_json};

pub fn remove_task_path(task_id: &str) -> String {
    format!("/v1/schedule/tasks/{task_id}/remove")
}

/* removes the waiting resume's task */
pub async fn remove_task(transport: &Transport, task_id: &str) -> ApiResult<OkReply> {
    post_json(transport, remove_task_path(task_id), &serde_json::json!({})).await
}
