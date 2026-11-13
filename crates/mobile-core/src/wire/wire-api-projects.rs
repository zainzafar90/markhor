use markhor_contract::ids::ProjectId;
use markhor_contract::project::{CloneProject, CreateProject, ProjectReply};

use crate::wire::wire_request::Request;
use crate::wire::wire_result::{ApiResult, Failure, decode_reply};
use crate::wire::wire_transport::{Transport, post_json};

pub const CLONE_PATH: &str = "/v1/projects/clone";

pub async fn create_project(
    transport: &Transport,
    body: &CreateProject,
) -> ApiResult<ProjectReply> {
    post_json(transport, "/v1/projects".to_owned(), body).await
}

pub async fn clone_project(transport: &Transport, body: &CloneProject) -> ApiResult<ProjectReply> {
    post_json(transport, CLONE_PATH.to_owned(), body).await
}

/* 204 on success, even when no clone runs */
pub async fn cancel_clone(transport: &Transport, id: ProjectId) -> ApiResult<()> {
    let request = Request::post(format!("/v1/projects/{id}/clone-cancel"), "{}".to_owned());

    match transport.send(&request).await {
        Ok(reply) if reply.status == 204 => Ok(()),
        Ok(reply) => decode_reply::<serde_json::Value>(&reply).map(drop),
        Err(reason) => Err(Failure::unknown(reason)),
    }
}
