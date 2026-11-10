use std::sync::Arc;

use markhor_contract::ids::ProjectId;
use markhor_contract::pull_request_detail::PrDetail;

use crate::ffi::ffi_error::CoreError;
use crate::pullrequest::pullrequest_detail_records::PullRequestDetail;
use crate::pullrequest::pullrequest_failure::plain;
use crate::pullrequest::pullrequest_session::{list_path, project_id};
use crate::session::session_core::Session;
use crate::wire::wire_request::Request;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_transport::{Transport, call};

pub fn detail_path(project: ProjectId, number: u64) -> String {
    format!("{}/{number}", list_path(project))
}

/* the route the web header reads */
pub async fn pull_request_detail(
    transport: &Transport,
    project: ProjectId,
    number: u64,
) -> ApiResult<PrDetail> {
    call(transport, Request::get(detail_path(project, number))).await
}

impl Session {
    pub async fn pull_request_detail(
        self: &Arc<Self>,
        project: &str,
        number: u64,
        ticket: Option<&str>,
    ) -> Result<PullRequestDetail, CoreError> {
        let id = project_id(project)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self
            .guard(
                &transport,
                pull_request_detail(&transport, id, number).await,
            )
            .map_err(plain)?;

        Ok(reply.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_detail_is_the_list_route_plus_the_number() {
        let id = ProjectId::new_v7();

        assert_eq!(detail_path(id, 12), format!("/v1/projects/{id}/prs/12"));
    }
}
