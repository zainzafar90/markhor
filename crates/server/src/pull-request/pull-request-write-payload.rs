use markhor_contract::pull_request_conversation::PrSide;
use markhor_contract::pull_request_write::{PrLineComment, PrVerdict};
use serde_json::{Map, Value, json};

use crate::op_error::OpError;

const REPLY: &str = "mutation($thread:ID!,$body:String!){addPullRequestReviewThreadReply(input:{pullRequestReviewThreadId:$thread,body:$body}){comment{id}}}";
const RESOLVE: &str =
    "mutation($thread:ID!){resolveReviewThread(input:{threadId:$thread}){thread{id}}}";
const UNRESOLVE: &str =
    "mutation($thread:ID!){unresolveReviewThread(input:{threadId:$thread}){thread{id}}}";

const ADD_REACTION: &str = "mutation($subject:ID!,$content:ReactionContent!){addReaction(input:{subjectId:$subject,content:$content}){reaction{content}}}";
const REMOVE_REACTION: &str = "mutation($subject:ID!,$content:ReactionContent!){removeReaction(input:{subjectId:$subject,content:$content}){reaction{content}}}";

/* user text goes in JSON values, not query */
fn bytes(value: &Value) -> Result<Vec<u8>, OpError> {
    serde_json::to_vec(value).map_err(|error| OpError::invalid(format!("cannot encode: {error}")))
}

pub fn reply(thread_id: &str, body: &str) -> Result<Vec<u8>, OpError> {
    bytes(&json!({ "query": REPLY, "variables": { "thread": thread_id, "body": body } }))
}

pub fn resolve(thread_id: &str, resolved: bool) -> Result<Vec<u8>, OpError> {
    let query = if resolved { RESOLVE } else { UNRESOLVE };

    bytes(&json!({ "query": query, "variables": { "thread": thread_id } }))
}

pub fn add_reaction(subject: &str, content: &str) -> Result<Vec<u8>, OpError> {
    bytes(
        &json!({ "query": ADD_REACTION, "variables": { "subject": subject, "content": content } }),
    )
}

pub fn remove_reaction(subject: &str, content: &str) -> Result<Vec<u8>, OpError> {
    bytes(
        &json!({ "query": REMOVE_REACTION, "variables": { "subject": subject, "content": content } }),
    )
}

fn side(side: PrSide) -> &'static str {
    match side {
        PrSide::Left => "LEFT",
        PrSide::Right => "RIGHT",
    }
}

fn event(verdict: PrVerdict) -> &'static str {
    match verdict {
        PrVerdict::Comment => "COMMENT",
        PrVerdict::Approve => "APPROVE",
        PrVerdict::RequestChanges => "REQUEST_CHANGES",
    }
}

fn line_comment(comment: &PrLineComment) -> Value {
    let mut each = json!({
        "path": comment.path,
        "line": comment.line,
        "side": side(comment.side),
        "body": comment.body,
    });

    if let Some(start) = comment.start_line {
        each["start_line"] = json!(start);
        each["start_side"] = json!(side(comment.side));
    }

    each
}

/* commit_id pins every comment to the reviewed head */
pub fn review(
    head: &str,
    verdict: PrVerdict,
    summary: Option<&str>,
    comments: &[PrLineComment],
) -> Result<Vec<u8>, OpError> {
    let mut payload = json!({
        "commit_id": head,
        "event": event(verdict),
        "comments": comments.iter().map(line_comment).collect::<Vec<_>>(),
    });

    if let Some(text) = summary.filter(|text| !text.trim().is_empty()) {
        payload["body"] = json!(text);
    }

    bytes(&payload)
}

/* only the given fields are sent */
pub fn edit(title: Option<&str>, body: Option<&str>) -> Result<Vec<u8>, OpError> {
    let mut payload = Map::new();

    if let Some(text) = title {
        payload.insert("title".to_owned(), json!(text));
    }

    if let Some(text) = body {
        payload.insert("body".to_owned(), json!(text));
    }

    bytes(&Value::Object(payload))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(raw: Vec<u8>) -> Value {
        serde_json::from_slice(&raw).unwrap()
    }

    #[test]
    fn hostile_text_stays_a_value_and_never_joins_the_query() {
        let text = "x\"){evil}\n$(id)";
        let sent = parsed(reply("PRRT_1", text).unwrap());

        assert_eq!(sent["variables"]["body"], json!(text));
        assert!(!sent["query"].as_str().unwrap().contains("evil"));
    }

    #[test]
    fn resolve_and_unresolve_use_their_own_mutation() {
        let on = parsed(resolve("T", true).unwrap());
        let off = parsed(resolve("T", false).unwrap());

        assert!(
            on["query"]
                .as_str()
                .unwrap()
                .contains("resolveReviewThread")
        );
        assert!(
            off["query"]
                .as_str()
                .unwrap()
                .contains("unresolveReviewThread")
        );
    }

    #[test]
    fn a_reaction_names_its_subject_and_kind_as_values() {
        let on = parsed(add_reaction("PRR_1", "EYES").unwrap());
        let off = parsed(remove_reaction("PRR_1", "EYES").unwrap());

        assert!(on["query"].as_str().unwrap().contains("addReaction("));
        assert!(off["query"].as_str().unwrap().contains("removeReaction("));
        assert_eq!(off["variables"]["subject"], json!("PRR_1"));
        assert_eq!(off["variables"]["content"], json!("EYES"));
    }

    #[test]
    fn a_range_comment_carries_a_start_line_on_the_same_side() {
        let comment = PrLineComment {
            path: "a.ts".to_owned(),
            line: 9,
            start_line: Some(5),
            side: PrSide::Left,
            body: "b".to_owned(),
        };
        let sent = parsed(review("h", PrVerdict::Comment, None, &[comment]).unwrap());

        assert_eq!(sent["comments"][0]["start_line"], json!(5));
        assert_eq!(sent["comments"][0]["start_side"], json!("LEFT"));
        assert!(sent.get("body").is_none());
    }

    #[test]
    fn an_edit_sends_only_what_it_was_given() {
        assert_eq!(parsed(edit(None, Some("")).unwrap()), json!({ "body": "" }));
    }
}
