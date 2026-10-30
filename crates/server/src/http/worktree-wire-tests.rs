#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::http::{HeaderMap, HeaderValue};
use markhor_contract::worktree::{KeepReason, WorktreeList};

use super::{list_for_client, modern, reasons_for_client, visible_event};

#[test]
fn worktree_extensions_require_explicit_wire_opt_in() {
    let mut headers = HeaderMap::new();

    assert!(!modern(&headers));
    headers.insert("x-markhor-worktrees", HeaderValue::from_static("2"));
    assert!(!modern(&headers));
    headers.insert("x-markhor-worktrees", HeaderValue::from_static("1"));
    assert!(modern(&headers));
}

#[test]
fn the_old_zenro_header_and_accept_parameter_still_opt_in() {
    let mut header = HeaderMap::new();
    let mut accept = HeaderMap::new();

    header.insert("x-zenro-worktrees", HeaderValue::from_static("1"));
    accept.insert(
        "accept",
        HeaderValue::from_static("application/json; zenro-worktrees=1"),
    );

    assert!(modern(&header) && modern(&accept));
}

#[test]
fn legacy_removals_only_use_preexisting_keep_reasons() {
    let reasons = vec![KeepReason::TerminalOpen, KeepReason::Shared];
    let mut legacy = reasons.clone();
    let mut current = reasons.clone();

    reasons_for_client(false, &mut legacy);
    reasons_for_client(true, &mut current);

    assert_eq!(legacy, vec![KeepReason::RunActive]);
    assert_eq!(current, reasons);
}

#[test]
fn legacy_lists_do_not_claim_partial_sizes_are_exact() {
    let mut list: WorktreeList = serde_json::from_str(include_str!(
        "../../../contract/fixtures/worktree-list-sized.json"
    ))
    .unwrap();

    list.worktrees[0].size_approx = true;

    let mut current = list.clone();

    list_for_client(false, &mut list);
    list_for_client(true, &mut current);

    assert!(!list.worktrees[0].size_approx);
    assert_eq!(list.worktrees[0].size_bytes, None);
    assert!(current.worktrees[0].size_approx);
    assert!(current.worktrees[0].size_bytes.is_some());
    assert!(
        !serde_json::to_value(list).unwrap()["worktrees"][0]
            .as_object()
            .unwrap()
            .contains_key("size_approx")
    );
}

#[test]
fn legacy_stream_filters_only_the_new_folder_event() {
    let folder = r#"{"type":"conversation.folder_changed","data":{}}"#;
    let title = r#"{"type":"conversation.renamed","data":{}}"#;

    assert!(!visible_event(false, folder).unwrap());
    assert!(visible_event(true, folder).unwrap());
    assert!(visible_event(false, title).unwrap());
    assert!(visible_event(false, "invalid").is_err());
}

#[test]
fn accept_parameters_negotiate_without_new_cors_headers() {
    let mut headers = axum::http::HeaderMap::new();

    for accept in [
        "application/json; markhor-worktrees=1",
        "text/event-stream; markhor-worktrees=1",
    ] {
        headers.insert("accept", accept.parse().unwrap());

        assert!(super::modern(&headers));
    }
}

#[test]
fn the_accept_new_clients_send_opts_in_under_either_spelling() {
    let mut headers = HeaderMap::new();

    headers.insert(
        "accept",
        HeaderValue::from_static(
            "application/json; markhor-worktrees=1; zenro-worktrees=1; markhor-summary=1; zenro-summary=1",
        ),
    );

    assert!(modern(&headers) && crate::http::summary_wire::reads_outcome(&headers));
    assert!(super::accepts(&headers, "zenro-worktrees=1"));
    assert!(super::accepts(&headers, "zenro-summary=1"));
}
