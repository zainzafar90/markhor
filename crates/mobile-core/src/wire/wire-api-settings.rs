use markhor_contract::agent_mcp::{ProjectAgentTools, ProjectAgentToolsReply};
use markhor_contract::idle_compaction::{IdleCompactionReply, IdleCompactionSetting};
use markhor_contract::ids::ProjectId;
use markhor_contract::shelf_setting::{ShelfReply, ShelfSetting};

use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_transport::{Transport, call, post_json};

const SHELF: &str = "/v1/settings/shelf";
const IDLE_COMPACTION: &str = "/v1/settings/idle-compaction";

pub async fn shelf(transport: &Transport) -> ApiResult<ShelfReply> {
    call(transport, Request::get(SHELF.to_owned())).await
}

pub async fn set_shelf(transport: &Transport, body: &ShelfSetting) -> ApiResult<ShelfReply> {
    post_json(transport, SHELF.to_owned(), body).await
}

pub async fn idle_compaction(transport: &Transport) -> ApiResult<IdleCompactionReply> {
    call(transport, Request::get(IDLE_COMPACTION.to_owned())).await
}

pub async fn set_idle_compaction(
    transport: &Transport,
    body: &IdleCompactionSetting,
) -> ApiResult<IdleCompactionReply> {
    post_json(transport, IDLE_COMPACTION.to_owned(), body).await
}

pub async fn agent_tools(
    transport: &Transport,
    project: ProjectId,
) -> ApiResult<ProjectAgentToolsReply> {
    call(
        transport,
        Request::get(format!("/v1/projects/{project}/agent-tools")),
    )
    .await
}

pub async fn set_agent_tools(
    transport: &Transport,
    project: ProjectId,
    body: &ProjectAgentTools,
) -> ApiResult<ProjectAgentToolsReply> {
    post_json(
        transport,
        format!("/v1/projects/{project}/agent-tools"),
        body,
    )
    .await
}
