use markhor_contract::ids::ScheduleTaskId;
use markhor_contract::schedule_task::{ScheduleTaskList, ScheduleTaskReply, SetScheduleEnabled};

use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_transport::{Transport, call, post_json};

pub async fn schedule_tasks(transport: &Transport) -> ApiResult<ScheduleTaskList> {
    call(transport, Request::get("/v1/schedule/tasks".to_owned())).await
}

pub async fn set_enabled(
    transport: &Transport,
    id: ScheduleTaskId,
    body: &SetScheduleEnabled,
) -> ApiResult<ScheduleTaskReply> {
    post_json(transport, format!("/v1/schedule/tasks/{id}/enabled"), body).await
}
