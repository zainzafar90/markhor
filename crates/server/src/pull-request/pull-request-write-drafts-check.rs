use zenro_contract::pull_request_draft::{PrDraftBody, PrDraftKind};

use crate::op_error::OpError;
use crate::pull_request::json::valid_oid;
use crate::pull_request::write_check::{
    LINE_COMMENTS_CAP, TEXT_CAP, check_line_comment, check_text, thread_id_ok,
};

/* a stored draft stays far below the request body limit */
pub const BODY_CAP: usize = 1024 * 1024;

pub fn kind_text(kind: PrDraftKind) -> &'static str {
    match kind {
        PrDraftKind::Comment => "comment",
        PrDraftKind::Reply => "reply",
        PrDraftKind::Review => "review",
    }
}

/* reply drafts are per thread; the others have none */
pub fn thread_key(kind: PrDraftKind, thread_id: Option<&str>) -> Result<String, OpError> {
    match (kind, thread_id) {
        (PrDraftKind::Reply, Some(id)) if thread_id_ok(id) => Ok(id.to_owned()),
        (PrDraftKind::Reply, _) => Err(OpError::invalid("a reply draft needs a valid thread id")),
        (_, None) => Ok(String::new()),
        (_, Some(_)) => Err(OpError::invalid("only a reply draft has a thread id")),
    }
}

fn check_review_only(body: &PrDraftBody) -> Result<(), OpError> {
    if body.kind == PrDraftKind::Review {
        if body.head.as_deref().is_some_and(|head| !valid_oid(head)) {
            return Err(OpError::invalid("the draft head is not a full commit id"));
        }

        if body.line_comments.len() > LINE_COMMENTS_CAP {
            return Err(OpError::invalid(format!(
                "a review draft holds at most {LINE_COMMENTS_CAP} line comments"
            )));
        }

        return body.line_comments.iter().try_for_each(check_line_comment);
    }

    if body.verdict.is_some() || body.head.is_some() || !body.line_comments.is_empty() {
        return Err(OpError::invalid(
            "only a review draft has a verdict, a head or line comments",
        ));
    }

    Ok(())
}

pub fn check_draft(body: &PrDraftBody) -> Result<(), OpError> {
    thread_key(body.kind, body.thread_id.as_deref())?;
    check_text("the draft", &body.text, TEXT_CAP)?;
    check_review_only(body)
}

#[cfg(test)]
#[path = "pull-request-write-drafts-check-tests.rs"]
mod tests;
