use markhor_contract::ids::{EnvironmentId, ProjectId};
use markhor_contract::pull_request_facts::PrGroup;

use super::*;

fn row(draft: bool, state: PrState, checks: Option<ChecksSummary>) -> PrListRow {
    PrListRow {
        number: 7,
        url: "https://github.com/a/b/pull/7".to_owned(),
        title: "Fix it".to_owned(),
        author: "zain".to_owned(),
        head_branch: "fix".to_owned(),
        base_branch: "main".to_owned(),
        draft,
        state,
        labels: Vec::new(),
        checks,
        review: None,
        additions: None,
        deletions: None,
        updated_at: "2026-11-10T00:00:00Z".to_owned(),
        group: PrGroup::Others,
        reason: None,
    }
}

#[test]
fn a_row_keeps_what_the_list_shows() {
    let mapped = PullRequestRow::from(row(false, PrState::Merged, Some(ChecksSummary::Failing)));

    assert_eq!(mapped.number, 7);
    assert_eq!(mapped.author, "zain");
    assert_eq!(mapped.state, PullRequestState::Merged);
    assert_eq!(mapped.checks, Some(PullRequestChecks::Failing));
}

#[test]
fn a_draft_flag_makes_an_open_row_a_draft() {
    let mapped = PullRequestRow::from(row(true, PrState::Open, None));

    assert_eq!(mapped.state, PullRequestState::Draft);
}

#[test]
fn no_checks_and_unknown_checks_both_show_nothing() {
    assert_eq!(checks_of(Some(ChecksSummary::NoChecks)), None);
    assert_eq!(checks_of(None), None);
}

#[test]
fn a_cursor_means_more_rows_wait() {
    let list = PrList {
        environment_id: EnvironmentId::new_v7(),
        project_id: ProjectId::new_v7(),
        repo: "a/b".to_owned(),
        rows: vec![row(false, PrState::Open, None)],
        next_cursor: Some("30".to_owned()),
        stacks: vec![],
    };
    let mapped = PullRequestList::from(list);

    assert_eq!(mapped.next_cursor.as_deref(), Some("30"));
    assert_eq!(mapped.rows.len(), 1);
}

#[test]
fn a_stacked_row_carries_its_place() {
    use markhor_contract::pull_request_stack::{PrStack, PrStackItem};

    let item = |number| PrStackItem {
        number,
        title: "t".to_owned(),
        state: PrState::Open,
    };
    let list = PrList {
        environment_id: EnvironmentId::new_v7(),
        project_id: ProjectId::new_v7(),
        repo: "a/b".to_owned(),
        rows: vec![row(false, PrState::Open, None)],
        next_cursor: None,
        stacks: vec![PrStack {
            items: vec![item(6), item(7)],
        }],
    };
    let place = PullRequestList::from(list).rows[0].stack.unwrap();

    assert_eq!((place.position, place.total), (2, 2));
}
