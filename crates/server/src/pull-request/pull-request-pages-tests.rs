use std::cell::RefCell;
use std::future::ready;

use super::*;
use crate::pull_request::checks::{build_checks, parse_pull as checks_pull};
use crate::pull_request::threads::{build_conversation, parse_pull as thread_pull};

const HEAD: &str = "3f9c2a71b0d84e5a96c1e7d2b4a8f0c35d6e1a92";
const MOVED: &str = "9a1e7d2b4a8f0c35d6e13f9c2a71b0d84e5a96c1";

fn page_info(next: Option<&str>) -> String {
    match next {
        Some(end) => format!(r#"{{"hasNextPage":true,"endCursor":"{end}"}}"#),
        None => r#"{"hasNextPage":false,"endCursor":"end"}"#.to_owned(),
    }
}

fn thread(id: &str) -> String {
    format!(
        r#"{{"id":"{id}","isResolved":false,"isOutdated":false,"viewerCanResolve":true,"path":"a.ts","line":1,"startLine":null,"diffSide":"RIGHT","comments":{{"totalCount":0,"nodes":[]}}}}"#
    )
}

fn conversation(threads: &[&str], total: u32, next: Option<&str>) -> String {
    let nodes: Vec<String> = threads.iter().map(|id| thread(id)).collect();

    format!(
        r#"{{"data":{{"repository":{{"pullRequest":{{"comments":{{"totalCount":0,"nodes":[]}},"reviews":{{"totalCount":0,"nodes":[]}},"reviewThreads":{{"totalCount":{total},"pageInfo":{},"nodes":[{}]}}}}}}}}}}"#,
        page_info(next),
        nodes.join(",")
    )
}

fn check(name: &str) -> String {
    format!(
        r#"{{"__typename":"StatusContext","context":"{name}","state":"SUCCESS","targetUrl":null,"isRequired":null}}"#
    )
}

fn checks(head: &str, names: &[&str], total: u32, next: Option<&str>) -> String {
    let nodes: Vec<String> = names.iter().map(|name| check(name)).collect();

    format!(
        r#"{{"data":{{"repository":{{"pullRequest":{{"headRefOid":"{head}","commits":{{"nodes":[{{"commit":{{"statusCheckRollup":{{"contexts":{{"totalCount":{total},"pageInfo":{},"nodes":[{}]}}}}}}}}]}}}}}}}}}}"#,
        page_info(next),
        nodes.join(",")
    )
}

#[tokio::test]
async fn threads_past_the_first_hundred_are_fetched_by_cursor() {
    let first = thread_pull(&conversation(&["t1", "t2"], 3, Some("c2"))).unwrap();
    let asked = RefCell::new(Vec::new());
    let all = read_pages(first, |at: Cursors| {
        asked.borrow_mut().push(at.threads.clone());

        ready(thread_pull(&conversation(&["t3"], 3, None)))
    })
    .await
    .unwrap();
    let read = build_conversation(all).unwrap();

    assert_eq!(*asked.borrow(), [Some("c2".to_owned())]);
    assert_eq!(read.threads.len(), 3);
    assert_eq!((read.threads_cut.shown, read.threads_cut.total), (3, 3));
}

#[tokio::test]
async fn a_single_page_is_never_asked_for_more() {
    let first = thread_pull(&conversation(&["t1"], 1, None)).unwrap();
    let calls = RefCell::new(0);
    let all = read_pages(first, |_: Cursors| {
        *calls.borrow_mut() += 1;

        ready(thread_pull(&conversation(&[], 1, None)))
    })
    .await
    .unwrap();

    assert_eq!(*calls.borrow(), 0);
    assert_eq!(build_conversation(all).unwrap().threads.len(), 1);
}

#[tokio::test]
async fn paging_stops_at_the_page_budget_and_the_cut_stays_visible() {
    let first = thread_pull(&conversation(&["t1"], 99, Some("c"))).unwrap();
    let calls = RefCell::new(0);
    let all = read_pages(first, |_: Cursors| {
        *calls.borrow_mut() += 1;

        ready(thread_pull(&conversation(&["more"], 99, Some("c"))))
    })
    .await
    .unwrap();
    let read = build_conversation(all).unwrap();

    assert_eq!(*calls.borrow(), EXTRA_PAGES);
    assert_eq!(
        (read.threads_cut.shown, read.threads_cut.total),
        (1 + EXTRA_PAGES as u32, 99)
    );
}

#[tokio::test]
async fn checks_past_the_first_hundred_are_joined() {
    let first = checks_pull(&checks(HEAD, &["a", "b"], 3, Some("c2"))).unwrap();
    let all = read_pages(first, |after: String| {
        assert_eq!(after, "c2");

        ready(checks_pull(&checks(HEAD, &["c"], 3, None)))
    })
    .await
    .unwrap();
    let read = build_checks(all).unwrap();

    assert_eq!(read.checks.checks.len(), 3);
    assert_eq!((read.checks.cut.shown, read.checks.cut.total), (3, 3));
}

#[tokio::test]
async fn a_head_that_moved_between_pages_stops_the_list_and_keeps_the_cut() {
    let first = checks_pull(&checks(HEAD, &["a", "b"], 3, Some("c2"))).unwrap();
    let all = read_pages(first, |_: String| {
        ready(checks_pull(&checks(MOVED, &["new"], 1, Some("again"))))
    })
    .await
    .unwrap();
    let read = build_checks(all).unwrap();

    assert_eq!(read.checks.head_sha, HEAD);
    assert_eq!(read.checks.checks.len(), 2);
    assert_eq!((read.checks.cut.shown, read.checks.cut.total), (2, 3));
}
