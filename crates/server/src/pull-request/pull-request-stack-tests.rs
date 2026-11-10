use serde_json::{Value, json};

use super::stacks_of;

fn pr(number: u64, head: &str, base: &str, extra: Value) -> Value {
    let mut value = json!({
        "number": number,
        "title": format!("PR {number}"),
        "state": "OPEN",
        "isDraft": false,
        "headRefName": head,
        "baseRefName": base,
        "isCrossRepository": false,
    });

    for (key, item) in extra.as_object().into_iter().flatten() {
        value[key] = item.clone();
    }

    value
}

fn numbers(listed: &[Value]) -> Vec<Vec<u64>> {
    stacks_of(listed)
        .iter()
        .map(|stack| stack.items.iter().map(|item| item.number).collect())
        .collect()
}

#[test]
fn a_chain_reads_parent_first() {
    let listed = [
        pr(3, "c", "b", json!({})),
        pr(1, "a", "main", json!({})),
        pr(2, "b", "a", json!({})),
    ];

    assert_eq!(numbers(&listed), vec![vec![1, 2, 3]]);
}

#[test]
fn plain_pull_requests_make_no_stack() {
    let listed = [pr(1, "a", "main", json!({})), pr(2, "b", "main", json!({}))];

    assert!(numbers(&listed).is_empty());
}

#[test]
fn a_fork_gives_one_stack_per_child() {
    let listed = [
        pr(1, "a", "main", json!({})),
        pr(2, "b", "a", json!({})),
        pr(3, "c", "a", json!({})),
    ];

    assert_eq!(numbers(&listed), vec![vec![1, 2], vec![1, 3]]);
}

#[test]
fn a_cycle_ends_without_looping() {
    let listed = [pr(1, "a", "b", json!({})), pr(2, "b", "a", json!({}))];

    assert!(numbers(&listed).is_empty());
}

#[test]
fn a_pull_request_based_on_itself_is_alone() {
    assert!(numbers(&[pr(1, "a", "a", json!({}))]).is_empty());
}

#[test]
fn a_cross_repo_head_is_never_a_parent() {
    let listed = [
        pr(1, "a", "main", json!({ "isCrossRepository": true })),
        pr(2, "b", "a", json!({})),
    ];

    assert!(numbers(&listed).is_empty());
}

#[test]
fn a_closed_parent_leaves_the_child_alone() {
    let listed = [
        pr(1, "a", "main", json!({ "state": "MERGED" })),
        pr(2, "b", "a", json!({})),
    ];

    assert!(numbers(&listed).is_empty());
}

#[test]
fn a_head_shared_by_two_is_ambiguous() {
    let listed = [
        pr(1, "a", "main", json!({})),
        pr(2, "a", "main", json!({})),
        pr(3, "b", "a", json!({})),
    ];

    assert!(numbers(&listed).is_empty());
}

#[test]
fn a_draft_keeps_its_state() {
    let listed = [
        pr(1, "a", "main", json!({})),
        pr(2, "b", "a", json!({ "isDraft": true })),
    ];
    let stacks = stacks_of(&listed);

    assert_eq!(
        stacks[0].items[1].state,
        markhor_contract::git_status::PrState::Draft
    );
}
