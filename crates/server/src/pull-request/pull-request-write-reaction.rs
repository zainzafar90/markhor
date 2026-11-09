/* ported from T3 Code (MIT): packages/source-control-github/src/server/pullRequestMutations.graphql.ts */
use markhor_contract::pull_request_conversation::PrConversation;
use markhor_contract::pull_request_write::{PrReactionSubject, PrWrite};

use crate::op_error::OpError;
use crate::pull_request::gh::{GH_DEADLINE, read_text};
use crate::pull_request::reactions::host_name;
use crate::pull_request::read::Reader;
use crate::pull_request::write_payload as payload;
use crate::pull_request::write_remark::{Kind, kind_in};
use crate::pull_request::write_run::gh_write;
use crate::pull_request::write_send::Target;
use crate::pull_request::write_stop::WriteStop;

const NODE_ID_CAP: usize = 256;
const GRAPHQL: [&str; 4] = ["api", "graphql", "--input", "-"];

/* ids are repo wide; check membership */
fn require_on_pull(
    conversation: &PrConversation,
    subject: &PrReactionSubject,
) -> Result<(), OpError> {
    let found = match subject {
        PrReactionSubject::Body => true,
        PrReactionSubject::Review { id } => {
            conversation.reviews.iter().any(|review| &review.id == id)
        }
        PrReactionSubject::Comment { id } => kind_in(conversation, id).is_some(),
    };

    if found {
        return Ok(());
    }

    Err(OpError::not_found("that item is not on this pull request"))
}

/* ids passed check_write: digits only */
fn node_path(
    target: &Target<'_>,
    conversation: &PrConversation,
    subject: &PrReactionSubject,
) -> String {
    let repo = target.scope.repo;
    let number = target.number;

    match subject {
        PrReactionSubject::Body => format!("repos/{repo}/pulls/{number}"),
        PrReactionSubject::Review { id } => format!("repos/{repo}/pulls/{number}/reviews/{id}"),
        PrReactionSubject::Comment { id } => match kind_in(conversation, id) {
            Some(Kind::Review) => format!("repos/{repo}/pulls/comments/{id}"),
            _ => format!("repos/{repo}/issues/comments/{id}"),
        },
    }
}

fn node_id_of(text: &str) -> Result<String, OpError> {
    let id = text.trim();
    let valid = !id.is_empty()
        && id.len() <= NODE_ID_CAP
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');

    if valid {
        return Ok(id.to_owned());
    }

    Err(OpError::invalid("the host sent no usable id"))
}

/* two calls: the host's id, then one mutation */
pub async fn react(
    target: &Target<'_>,
    reader: &Reader<'_>,
    write: &PrWrite,
) -> Result<(), WriteStop> {
    let PrWrite::Reaction {
        subject,
        content,
        on,
    } = write
    else {
        return Err(OpError::invalid("that write is not a reaction").into());
    };
    let conversation = reader.conversation(target.number, true).await?;

    require_on_pull(&conversation, subject)?;

    let path = node_path(target, &conversation, subject);
    let lookup = ["api", path.as_str(), "--jq", ".node_id"];
    let text = read_text(target.scope.dir, &lookup, NODE_ID_CAP * 4).await?;
    let node = node_id_of(&text)?;
    let name = host_name(*content);
    let body = if *on {
        payload::add_reaction(&node, name)?
    } else {
        payload::remove_reaction(&node, name)?
    };

    Ok(gh_write(target.scope.dir, &GRAPHQL, Some(body), GH_DEADLINE).await?)
}

#[cfg(test)]
#[path = "pull-request-write-reaction-tests.rs"]
mod tests;
