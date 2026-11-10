use markhor_contract::pull_request_write::{PrLineComment, PrReactionSubject, PrVerdict, PrWrite};

use crate::op_error::OpError;
use crate::pull_request::write_people::{check_labels, check_reviewers};

pub const TEXT_CAP: usize = 64 * 1024;
pub const TITLE_CAP: usize = 256;
pub const LINE_COMMENTS_CAP: usize = 50;
pub const PATH_CAP: usize = 4096;
const THREAD_ID_CAP: usize = 128;
const COMMENT_ID_CAP: usize = 20;

pub fn over(text: &str, cap: usize) -> bool {
    text.chars().nth(cap).is_some()
}

pub fn thread_id_ok(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= THREAD_ID_CAP
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/* no NUL bytes in gh text */
pub fn check_text(what: &str, text: &str, cap: usize) -> Result<(), OpError> {
    if text.contains('\0') {
        return Err(OpError::invalid(format!("{what} has a NUL character")));
    }

    if over(text, cap) {
        return Err(OpError::invalid(format!("{what} is over {cap} characters")));
    }

    Ok(())
}

fn required(what: &str, text: &str) -> Result<(), OpError> {
    check_text(what, text, TEXT_CAP)?;

    if text.trim().is_empty() {
        return Err(OpError::invalid(format!("{what} is empty")));
    }

    Ok(())
}

pub fn check_line_comment(comment: &PrLineComment) -> Result<(), OpError> {
    if comment.path.is_empty() || comment.path.len() > PATH_CAP || comment.path.contains('\0') {
        return Err(OpError::invalid("a line comment has no valid file path"));
    }

    if comment.line == 0 || comment.start_line.is_some_and(|start| start == 0) {
        return Err(OpError::invalid("line numbers start at 1"));
    }

    if comment.start_line.is_some_and(|start| start > comment.line) {
        return Err(OpError::invalid(
            "a line range must not end before it starts",
        ));
    }

    required("a line comment", &comment.body)
}

fn check_review(
    verdict: PrVerdict,
    summary: Option<&str>,
    comments: &[PrLineComment],
) -> Result<(), OpError> {
    if let Some(text) = summary {
        check_text("the review summary", text, TEXT_CAP)?;
    }

    if comments.len() > LINE_COMMENTS_CAP {
        return Err(OpError::invalid(format!(
            "a review holds at most {LINE_COMMENTS_CAP} line comments"
        )));
    }

    for comment in comments {
        check_line_comment(comment)?;
    }

    let has_summary = summary.is_some_and(|text| !text.trim().is_empty());

    if verdict != PrVerdict::Approve && !has_summary && comments.is_empty() {
        return Err(OpError::invalid(
            "this review needs a summary or at least one line comment",
        ));
    }

    Ok(())
}

fn check_edit(title: Option<&str>, body: Option<&str>) -> Result<(), OpError> {
    if title.is_none() && body.is_none() {
        return Err(OpError::invalid("an edit needs a title or a body"));
    }

    if let Some(text) = title {
        check_text("the title", text, TITLE_CAP)?;

        if text.trim().is_empty() {
            return Err(OpError::invalid("the title is empty"));
        }
    }

    body.map_or(Ok(()), |text| check_text("the body", text, TEXT_CAP))
}

/* digits join a rest path */
fn check_comment_id(id: &str) -> Result<(), OpError> {
    if !id.is_empty() && id.len() <= COMMENT_ID_CAP && id.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Ok(());
    }

    Err(OpError::invalid("the comment id is not a valid id"))
}

fn check_subject(subject: &PrReactionSubject) -> Result<(), OpError> {
    match subject {
        PrReactionSubject::Comment { id } | PrReactionSubject::Review { id } => {
            check_comment_id(id)
        }
        PrReactionSubject::Body => Ok(()),
    }
}

fn check_thread(id: &str) -> Result<(), OpError> {
    if thread_id_ok(id) {
        return Ok(());
    }

    Err(OpError::invalid("the thread id is not a valid id"))
}

/* validate before any gh call */
pub fn check_write(write: &PrWrite) -> Result<(), OpError> {
    match write {
        PrWrite::Comment { body } => required("the comment", body),
        PrWrite::Reply { thread_id, body } => {
            check_thread(thread_id)?;
            required("the reply", body)
        }
        PrWrite::Resolve { thread_id, .. } => check_thread(thread_id),
        PrWrite::Review {
            verdict,
            summary,
            comments,
        } => check_review(*verdict, summary.as_deref(), comments),
        PrWrite::Edit { title, body } => check_edit(title.as_deref(), body.as_deref()),
        PrWrite::React { comment_id, .. } => check_comment_id(comment_id),
        PrWrite::Reaction { subject, .. } => check_subject(subject),
        PrWrite::EditComment { comment_id, body } => {
            check_comment_id(comment_id)?;
            required("the comment", body)
        }
        PrWrite::Labels { add, remove } => check_labels(add, remove),
        PrWrite::Reviewers {
            logins, team_slugs, ..
        } => check_reviewers(logins, team_slugs),
        PrWrite::Ready { .. }
        | PrWrite::Rerun {}
        | PrWrite::Open { .. }
        | PrWrite::UpdateBranch {}
        | PrWrite::DeleteBranch {}
        | PrWrite::Revert {}
        | PrWrite::ApproveWorkflows {}
        | PrWrite::AutoMerge { .. } => Ok(()),
    }
}

#[cfg(test)]
#[path = "pull-request-write-check-tests.rs"]
mod tests;
