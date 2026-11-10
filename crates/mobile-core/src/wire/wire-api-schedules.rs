use markhor_contract::schedule_task::ScheduleTaskList;

use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_transport::{Transport, call};

pub async fn schedule_tasks(transport: &Transport) -> ApiResult<ScheduleTaskList> {
    call(transport, Request::get("/v1/schedule/tasks".to_owned())).await
}
