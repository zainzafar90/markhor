use std::sync::Arc;

use markhor_contract::ids::ProjectId;
use markhor_contract::pull_request_write::{PrVerdict, PrWrite, PrWriteReply, PrWriteRequest};

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::pullrequest::pullrequest_failure::plain;
use crate::pullrequest::pullrequest_session::{list_path, project_id};
use crate::session::session_core::Session;
use crate::wire::wire_result::ApiResult;
use crate::wire::wire_transport::{Transport, post_json};

/* the server's own text cap, in characters */
pub const COMMENT_CAP: usize = 64 * 1024;

pub fn write_path(project: ProjectId) -> String {
    format!("{}/write", list_path(project))
}

pub fn comment_body(text: &str) -> Result<String, CoreError> {
    let body = text.trim();

    if body.is_empty() {
        return Err(CoreError::invalid("the comment is empty"));
    }

    if body.contains('\0') || body.chars().nth(COMMENT_CAP).is_some() {
        return Err(CoreError::invalid("the comment is not valid"));
    }

    Ok(body.to_owned())
}

pub fn approval() -> PrWrite {
    PrWrite::Review {
        verdict: PrVerdict::Approve,
        summary: None,
        comments: Vec::new(),
    }
}

pub fn head_sha(head: &str) -> Result<String, CoreError> {
    let valid = !head.is_empty() && head.len() <= 64 && head.bytes().all(|b| b.is_ascii_hexdigit());

    if !valid {
        return Err(CoreError::invalid("the pull request head is not valid"));
    }

    Ok(head.to_owned())
}

/* the head the user saw, so the server's head check holds */
async fn send(
    transport: &Transport,
    project: ProjectId,
    number: u64,
    head: String,
    write: PrWrite,
) -> ApiResult<PrWriteReply> {
    let request = PrWriteRequest {
        number,
        head,
        write,
        draft_revision: None,
    };

    post_json(transport, write_path(project), &request).await
}

impl Session {
    async fn write_pull_request(
        self: &Arc<Self>,
        project: &str,
        number: u64,
        head: String,
        write: PrWrite,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let id = project_id(project)?;
        let transport = self.pinned_with_ticket(ticket)?;

        self.guard(&transport, send(&transport, id, number, head, write).await)
            .map(|_| ())
            .map_err(plain)
    }
}

#[uniffi::export]
impl MarkhorClient {
    pub async fn pull_request_comment(
        &self,
        project_id: String,
        number: u64,
        head: String,
        text: String,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();
        let body = comment_body(&text)?;
        let head = head_sha(&head)?;

        self.run(async move {
            let write = PrWrite::Comment { body };

            session
                .write_pull_request(&project_id, number, head, write, ticket.as_deref())
                .await
        })
        .await
    }

    pub async fn pull_request_approve(
        &self,
        project_id: String,
        number: u64,
        head: String,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();
        let head = head_sha(&head)?;

        self.run(async move {
            session
                .write_pull_request(&project_id, number, head, approval(), ticket.as_deref())
                .await
        })
        .await
    }
}

#[cfg(test)]
#[path = "pullrequest-write-tests.rs"]
mod tests;
