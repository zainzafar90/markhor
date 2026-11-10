use markhor_contract::block::{BlockPage, ConversationList};
use markhor_contract::browse::BrowsePage;
use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::project::ProjectList;
use markhor_contract::reply::EnvironmentInfo;
use markhor_contract::schedule_task::ResumeOfferReply;
use markhor_contract::todo_list::TodoListReply;
use markhor_contract::turn_diff::TurnList;
use markhor_contract::usage_limits::LimitsReply;
use markhor_contract::worktree_base::BaseList;
use markhor_contract::worktree_settings::ProjectNewChats;

use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_routes::{chat_path, query_string};
use crate::wire::wire_transport::{Transport, call};

pub const PAGE_LIMIT: u32 = 100;
pub const PROJECT_PAGE_LIMIT: u32 = 50;

pub async fn environment(transport: &Transport) -> ApiResult<EnvironmentInfo> {
    call(transport, Request::get("/v1/environment".into())).await
}

pub async fn conversations(transport: &Transport) -> ApiResult<ConversationList> {
    call(transport, Request::get("/v1/conversations".into())).await
}

pub async fn projects(transport: &Transport, cursor: Option<String>) -> ApiResult<ProjectList> {
    let query = query_string(&[
        ("limit", Some(PROJECT_PAGE_LIMIT.to_string())),
        ("cursor", cursor),
    ]);

    call(transport, Request::get(format!("/v1/projects{query}"))).await
}

pub async fn browse(
    transport: &Transport,
    path: Option<String>,
    cursor: Option<String>,
) -> ApiResult<BrowsePage> {
    let query = query_string(&[("path", path), ("cursor", cursor)]);

    call(transport, Request::get(format!("/v1/browse{query}"))).await
}

pub async fn blocks(transport: &Transport, id: ConversationId, limit: u32) -> ApiResult<BlockPage> {
    let query = query_string(&[("limit", Some(limit.to_string()))]);

    call(
        transport,
        Request::get(chat_path(id, &format!("blocks{query}"))),
    )
    .await
}

pub async fn todos(transport: &Transport, id: ConversationId) -> ApiResult<TodoListReply> {
    call(transport, Request::get(chat_path(id, "todos"))).await
}

pub async fn turns(transport: &Transport, id: ConversationId) -> ApiResult<TurnList> {
    call(transport, Request::get(chat_path(id, "turns"))).await
}

pub async fn usage_limits(transport: &Transport) -> ApiResult<LimitsReply> {
    call(transport, Request::get("/v1/usage/limits".into())).await
}

pub async fn project_new_chats(transport: &Transport, id: ProjectId) -> ApiResult<ProjectNewChats> {
    let path = format!("/v1/projects/{id}/new-chats");

    call(transport, Request::get(path)).await
}

pub async fn project_bases(transport: &Transport, id: ProjectId) -> ApiResult<BaseList> {
    call(transport, Request::get(format!("/v1/projects/{id}/bases"))).await
}

pub async fn resume_offer(
    transport: &Transport,
    id: ConversationId,
) -> ApiResult<ResumeOfferReply> {
    call(transport, Request::get(chat_path(id, "schedule/resume"))).await
}
