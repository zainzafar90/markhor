use std::str::FromStr;
use std::sync::Arc;

use markhor_contract::ids::ProjectId;
use markhor_contract::pull_request_list::PrList;
use uuid::Uuid;

use crate::ffi::ffi_error::CoreError;
use crate::pullrequest::pullrequest_failure::plain;
use crate::pullrequest::pullrequest_records::PullRequestList;
use crate::session::session_core::Session;
use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_transport::{Transport, call};

pub fn list_path(project: ProjectId) -> String {
    format!("/v1/projects/{project}/prs")
}

/* first page, open pull requests, no gh refresh */
pub async fn pull_requests(transport: &Transport, project: ProjectId) -> ApiResult<PrList> {
    call(transport, Request::get(list_path(project))).await
}

fn project_id(text: &str) -> Result<ProjectId, CoreError> {
    Uuid::from_str(text)
        .map(ProjectId)
        .map_err(|_| CoreError::invalid("the project is not a valid id"))
}

impl Session {
    pub async fn pull_requests(
        self: &Arc<Self>,
        project: &str,
        ticket: Option<&str>,
    ) -> Result<PullRequestList, CoreError> {
        let id = project_id(project)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self
            .guard(&transport, pull_requests(&transport, id).await)
            .map_err(plain)?;

        Ok(reply.into())
    }
}

#[cfg(test)]
#[path = "pullrequest-session-tests.rs"]
mod tests;
