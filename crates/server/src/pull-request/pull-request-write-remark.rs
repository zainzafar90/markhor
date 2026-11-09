/* ported from T3 Code (MIT): packages/source-control-github/src/server/pullRequestMutations.graphql.ts */
use markhor_contract::pull_request_conversation::PrConversation;
use markhor_contract::pull_request_write::{PrReaction, PrWrite};
use serde_json::{Value, json};

use crate::op_error::OpError;
use crate::pull_request::gh::GH_DEADLINE;
use crate::pull_request::read::Reader;
use crate::pull_request::write_run::gh_write;
use crate::pull_request::write_send::Target;
use crate::pull_request::write_stop::WriteStop;

/* each kind has its own host call */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Issue,
    Review,
}

fn comment_id(write: &PrWrite) -> Option<&str> {
    match write {
        PrWrite::React { comment_id, .. } | PrWrite::EditComment { comment_id, .. } => {
            Some(comment_id)
        }
        _ => None,
    }
}

pub fn kind_in(conversation: &PrConversation, id: &str) -> Option<Kind> {
    if conversation.comments.iter().any(|comment| comment.id == id) {
        return Some(Kind::Issue);
    }

    conversation
        .threads
        .iter()
        .any(|thread| thread.comments.iter().any(|comment| comment.id == id))
        .then_some(Kind::Review)
}

fn reaction_name(content: PrReaction) -> &'static str {
    match content {
        PrReaction::ThumbsUp => "+1",
        PrReaction::ThumbsDown => "-1",
        PrReaction::Laugh => "laugh",
        PrReaction::Hooray => "hooray",
        PrReaction::Confused => "confused",
        PrReaction::Heart => "heart",
        PrReaction::Rocket => "rocket",
        PrReaction::Eyes => "eyes",
    }
}

/* id passed check_write: digits only */
fn path_of(repo: &str, kind: Kind, id: &str, tail: &str) -> String {
    let family = match kind {
        Kind::Issue => "issues",
        Kind::Review => "pulls",
    };

    format!("repos/{repo}/{family}/comments/{id}{tail}")
}

fn encoded(value: &Value) -> Result<Vec<u8>, OpError> {
    serde_json::to_vec(value).map_err(|error| OpError::invalid(format!("cannot encode: {error}")))
}

fn not_a_comment_write() -> WriteStop {
    OpError::invalid("that write is not about a comment").into()
}

/* ids are repo wide; check membership */
pub async fn remark(
    target: &Target<'_>,
    reader: &Reader<'_>,
    write: &PrWrite,
) -> Result<(), WriteStop> {
    let id = comment_id(write).ok_or_else(not_a_comment_write)?;
    let conversation = reader.conversation(target.number, true).await?;
    let Some(kind) = kind_in(&conversation, id) else {
        return Err(OpError::not_found("that comment is not on this pull request").into());
    };
    let (tail, verb, body) = match write {
        PrWrite::React { content, .. } => (
            "/reactions",
            "POST",
            encoded(&json!({ "content": reaction_name(*content) }))?,
        ),
        PrWrite::EditComment { body, .. } => ("", "PATCH", encoded(&json!({ "body": body }))?),
        _ => return Err(not_a_comment_write()),
    };
    let path = path_of(target.scope.repo, kind, id, tail);
    let args = ["api", path.as_str(), "--method", verb, "--input", "-"];

    Ok(gh_write(target.scope.dir, &args, Some(body), GH_DEADLINE).await?)
}

#[cfg(test)]
#[path = "pull-request-write-remark-tests.rs"]
mod tests;
