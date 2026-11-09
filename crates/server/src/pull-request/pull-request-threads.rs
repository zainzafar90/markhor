use markhor_contract::pull_request_conversation::{
    PrComment, PrConversation, PrReview, PrReviewVerdict, PrSide, PrThread,
};
use markhor_contract::pull_request_facts::{PrCut, PrFailure};

use crate::pull_request::json::{author_name, unreadable};
use crate::pull_request::reactions::counts_of;
use crate::pull_request::text::clean;
use crate::pull_request::threads_shape::{
    Connection, Envelope, Pull, RawComment, RawReview, RawThread,
};

pub const QUERY: &str = "query($owner:String!,$name:String!,$number:Int!,$commentsAfter:String,$reviewsAfter:String,$threadsAfter:String){repository(owner:$owner,name:$name){pullRequest(number:$number){reactionGroups{content viewerHasReacted reactors{totalCount}} comments(first:100,after:$commentsAfter){totalCount pageInfo{hasNextPage endCursor} nodes{databaseId author{login __typename} body createdAt url viewerCanUpdate reactionGroups{content viewerHasReacted reactors{totalCount}}}} reviews(first:100,after:$reviewsAfter){totalCount pageInfo{hasNextPage endCursor} nodes{databaseId author{login __typename} state body submittedAt reactionGroups{content viewerHasReacted reactors{totalCount}}}} reviewThreads(first:100,after:$threadsAfter){totalCount pageInfo{hasNextPage endCursor} nodes{id isResolved isOutdated viewerCanResolve path line startLine diffSide comments(first:50){totalCount nodes{databaseId author{login __typename} body createdAt url viewerCanUpdate reactionGroups{content viewerHasReacted reactors{totalCount}}}}}}}}}";

pub const BODY_CAP: usize = 16 * 1024;

const LINK_CAP: usize = 2048;

pub fn parse_pull(text: &str) -> Result<Pull, PrFailure> {
    let envelope: Envelope =
        serde_json::from_str(text).map_err(|error| unreadable("conversation", error))?;

    envelope
        .data
        .and_then(|data| data.repository)
        .and_then(|repository| repository.pull_request)
        .ok_or_else(|| unreadable("conversation", "no pull request in the reply"))
}

#[cfg(test)]
pub fn parse_conversation(text: &str) -> Result<PrConversation, PrFailure> {
    build_conversation(parse_pull(text)?)
}

pub fn build_conversation(pull: Pull) -> Result<PrConversation, PrFailure> {
    let comments_cut = cut_of(&pull.comments);
    let threads_cut = cut_of(&pull.threads);
    let (reviews, reviews_cut) = reviews_of(pull.reviews)?;
    let threads = pull
        .threads
        .nodes
        .into_iter()
        .map(thread_of)
        .collect::<Result<_, _>>()?;

    Ok(PrConversation {
        body_reactions: counts_of(pull.reactions),
        comments: pull.comments.nodes.into_iter().map(comment_of).collect(),
        comments_cut,
        reviews,
        reviews_cut,
        threads,
        threads_cut,
    })
}

fn cut_of<T>(connection: &Connection<T>) -> PrCut {
    let shown = u32::try_from(connection.nodes.len()).unwrap_or(u32::MAX);

    PrCut {
        shown,
        total: connection.total.max(shown),
    }
}

fn comment_of(raw: RawComment) -> PrComment {
    let (body, body_cut) = clean(&raw.body, BODY_CAP);

    PrComment {
        id: raw.id.to_string(),
        bot: raw.author.as_ref().is_some_and(|author| author.bot()),
        author: author_name(raw.author.as_ref()),
        body,
        body_cut,
        created_at: raw.created,
        url: web_link(raw.url),
        can_edit: raw.can_edit,
        reactions: counts_of(raw.reactions),
    }
}

/* pending reviews count in neither number */
fn reviews_of(connection: Connection<RawReview>) -> Result<(Vec<PrReview>, PrCut), PrFailure> {
    let mut pending = 0_u32;
    let mut reviews = Vec::new();

    for raw in connection.nodes {
        let Some(verdict) = verdict_of(&raw.state)? else {
            pending += 1;

            continue;
        };
        let (body, body_cut) = clean(&raw.body, BODY_CAP);

        reviews.push(PrReview {
            id: raw.id.to_string(),
            bot: raw.author.as_ref().is_some_and(|author| author.bot()),
            author: author_name(raw.author.as_ref()),
            verdict,
            body,
            body_cut,
            submitted_at: raw.submitted.unwrap_or_default(),
            reactions: counts_of(raw.reactions),
        });
    }

    let shown = u32::try_from(reviews.len()).unwrap_or(u32::MAX);
    let total = connection.total.saturating_sub(pending).max(shown);

    Ok((reviews, PrCut { shown, total }))
}

fn verdict_of(state: &str) -> Result<Option<PrReviewVerdict>, PrFailure> {
    match state {
        "APPROVED" => Ok(Some(PrReviewVerdict::Approved)),
        "CHANGES_REQUESTED" => Ok(Some(PrReviewVerdict::ChangesRequested)),
        "COMMENTED" => Ok(Some(PrReviewVerdict::Commented)),
        "DISMISSED" => Ok(Some(PrReviewVerdict::Dismissed)),
        "PENDING" => Ok(None),
        other => Err(unreadable("conversation", format!("review state {other}"))),
    }
}

fn thread_of(raw: RawThread) -> Result<PrThread, PrFailure> {
    let side = match raw.side.as_str() {
        "LEFT" => PrSide::Left,
        "RIGHT" => PrSide::Right,
        other => return Err(unreadable("conversation", format!("diff side {other}"))),
    };
    let comments_cut = cut_of(&raw.comments);

    Ok(PrThread {
        id: raw.id,
        path: clean(&raw.path, LINK_CAP).0,
        line: raw.line,
        start_line: raw.start_line,
        side,
        outdated: raw.outdated,
        resolved: raw.resolved,
        can_resolve: raw.can_resolve,
        comments: raw.comments.nodes.into_iter().map(comment_of).collect(),
        comments_cut,
    })
}

fn web_link(url: Option<String>) -> Option<String> {
    url.filter(|link| link.starts_with("https://") || link.starts_with("http://"))
        .map(|link| clean(&link, LINK_CAP).0)
}

#[cfg(test)]
#[path = "pull-request-threads-tests.rs"]
mod tests;
