#![allow(clippy::unwrap_used, clippy::expect_used)]

use MergeMethod::{Merge, Rebase, Squash};
use markhor_contract::reply::ErrorCode;

use super::*;

#[test]
fn only_the_methods_the_repo_allows_are_listed_in_githubs_order() {
    let text = r#"{"nameWithOwner":"a/b","mergeCommitAllowed":false,"squashMergeAllowed":true,"rebaseMergeAllowed":true}"#;

    assert_eq!(parse_repo(text).unwrap().allowed, [Squash, Rebase]);
}

#[test]
fn a_repo_allowing_nothing_is_refused_instead_of_guessing() {
    let text = r#"{"nameWithOwner":"a/b"}"#;

    assert!(matches!(
        parse_repo(text),
        Err(OpError::Rejected {
            code: ErrorCode::Invalid,
            ..
        })
    ));
}

#[test]
fn a_reply_without_a_repo_name_is_refused_because_nothing_can_be_remembered() {
    let text = r#"{"mergeCommitAllowed":true}"#;

    assert!(parse_repo(text).is_err());
}

#[test]
fn the_default_prefers_last_used_then_squash_then_the_first_allowed() {
    assert_eq!(default_method(&[Merge, Squash], Some(Merge)), Some(Merge));
    assert_eq!(default_method(&[Merge, Squash], None), Some(Squash));
    assert_eq!(default_method(&[Merge, Rebase], None), Some(Merge));
    assert_eq!(default_method(&[Merge, Squash], Some(Rebase)), Some(Squash));
    assert_eq!(default_method(&[], None), None);
}

#[test]
fn a_named_method_the_repo_dropped_is_refused_not_swapped() {
    assert!(choose(&[Merge, Rebase], Some(Squash), None).is_err());
    assert_eq!(
        choose(&[Merge, Rebase], Some(Rebase), None).unwrap(),
        Rebase
    );
}
