use markhor_contract::project::{CloneProject, CreateProject, ProjectReply};

use crate::wire::wire_result::ApiResult;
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
