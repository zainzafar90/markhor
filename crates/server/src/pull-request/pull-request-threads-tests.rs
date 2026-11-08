use super::{BODY_CAP, parse_conversation};
use markhor_contract::pull_request_conversation::{PrReviewVerdict, PrSide};

fn comment(id: u64, login: &str, kind: &str, body: &str) -> String {
    format!(
        r#"{{"databaseId":{id},"author":{{"login":"{login}","__typename":"{kind}"}},"body":{body},"createdAt":"2026-10-26T08:30:00Z","url":"https://github.com/z/r/pull/1#c{id}"}}"#
    )
}

fn wrap(comments: &str, reviews: &str, threads: &str, counts: (u32, u32, u32)) -> String {
    format!(
        r#"{{"data":{{"repository":{{"pullRequest":{{"comments":{{"totalCount":{},"nodes":[{comments}]}},"reviews":{{"totalCount":{},"nodes":[{reviews}]}},"reviewThreads":{{"totalCount":{},"nodes":[{threads}]}}}}}}}}}}"#,
        counts.0, counts.1, counts.2
    )
}

fn thread(extra: &str, replies: &str, total: u32) -> String {
    format!(
        r#"{{"id":"PRRT_1","isResolved":false,"isOutdated":false,"viewerCanResolve":true,"path":"src/a.ts","line":18,"startLine":null,"diffSide":"RIGHT"{extra},"comments":{{"totalCount":{total},"nodes":[{replies}]}}}}"#
    )
}

#[test]
fn a_bot_comment_is_flagged_and_ids_are_text() {
    let text = wrap(
        &comment(4002, "ci", "Bot", r#""Preview ready.""#),
        "",
        "",
        (1, 0, 0),
    );
    let read = parse_conversation(&text).unwrap();

    assert_eq!(read.comments[0].id, "4002");
    assert!(read.comments[0].bot);
    assert_eq!(read.comments_cut.total, 1);
}

#[test]
fn counts_beyond_what_came_back_are_reported_as_cuts() {
    let text = wrap(
        &comment(1, "a", "User", r#""x""#),
        "",
        &thread("", &comment(2, "a", "User", r#""y""#), 2000),
        (300, 0, 12),
    );
    let read = parse_conversation(&text).unwrap();

    assert_eq!((read.comments_cut.shown, read.comments_cut.total), (1, 300));
    assert_eq!((read.threads_cut.shown, read.threads_cut.total), (1, 12));
    assert_eq!(
        (
            read.threads[0].comments_cut.shown,
            read.threads[0].comments_cut.total
        ),
        (1, 2000)
    );
    assert_eq!((read.reviews_cut.shown, read.reviews_cut.total), (0, 0));
}

#[test]
fn a_long_body_is_cut_and_says_so() {
    let long = format!("\"{}\"", "x".repeat(BODY_CAP + 10));
    let text = wrap(&comment(1, "a", "User", &long), "", "", (1, 0, 0));
    let read = parse_conversation(&text).unwrap();

    assert!(read.comments[0].body_cut);
    assert_eq!(read.comments[0].body.len(), BODY_CAP);
}

#[test]
fn a_token_in_a_body_is_redacted() {
    let text = wrap(
        &comment(1, "a", "User", r#""key ghp_abcdefghijkl1234""#),
        "",
        "",
        (1, 0, 0),
    );
    let read = parse_conversation(&text).unwrap();

    assert_eq!(read.comments[0].body, "key ***");
}

#[test]
fn an_outdated_thread_keeps_its_null_line_and_its_side() {
    let node = thread("", &comment(2, "a", "User", r#""y""#), 1)
        .replace(r#""line":18"#, r#""line":null"#)
        .replace("false,\"viewerCanResolve", "true,\"viewerCanResolve")
        .replace("RIGHT", "LEFT");
    let read = parse_conversation(&wrap("", "", &node, (0, 0, 1))).unwrap();
    let found = &read.threads[0];

    assert_eq!(found.line, None);
    assert_eq!(found.side, PrSide::Left);
    assert!(found.can_resolve);
}

#[test]
fn a_pending_review_is_left_out_and_verdicts_map() {
    let review = |id: u64, state: &str, at: &str| {
        format!(
            r#"{{"databaseId":{id},"author":{{"login":"r","__typename":"User"}},"state":"{state}","body":"b","submittedAt":{at}}}"#
        )
    };
    let reviews = [
        review(1, "CHANGES_REQUESTED", r#""2026-10-26T08:40:00Z""#),
        review(2, "PENDING", "null"),
    ]
    .join(",");
    let read = parse_conversation(&wrap("", &reviews, "", (0, 2, 0))).unwrap();

    assert_eq!(read.reviews.len(), 1);
    assert_eq!(read.reviews[0].verdict, PrReviewVerdict::ChangesRequested);
    assert_eq!(read.reviews_cut.total, 1);
}

#[test]
fn an_unknown_review_state_is_an_unreadable_reply() {
    let review = r#"{"databaseId":1,"author":null,"state":"WEIRD","body":"","submittedAt":"2026-10-26T08:40:00Z"}"#;

    assert!(parse_conversation(&wrap("", review, "", (0, 1, 0))).is_err());
}

#[test]
fn a_deleted_author_reads_as_ghost() {
    let node =
        comment(1, "a", "User", r#""x""#).replace(r#"{"login":"a","__typename":"User"}"#, "null");
    let read = parse_conversation(&wrap(&node, "", "", (1, 0, 0))).unwrap();

    assert_eq!(read.comments[0].author, "ghost");
}

#[test]
fn the_hosts_edit_permission_reaches_the_comment_and_defaults_to_no() {
    let own = comment(4001, "zain", "User", r#""mine""#)
        .replace(r#""url""#, r#""viewerCanUpdate":true,"url""#);
    let other = comment(4002, "ci", "User", r#""theirs""#);
    let read = parse_conversation(&wrap(&format!("{own},{other}"), "", "", (2, 0, 0))).unwrap();

    assert!(read.comments[0].can_edit);
    assert!(!read.comments[1].can_edit);
}

#[test]
fn a_missing_pull_request_is_an_unreadable_reply() {
    assert!(parse_conversation(r#"{"data":{"repository":{"pullRequest":null}}}"#).is_err());
}
