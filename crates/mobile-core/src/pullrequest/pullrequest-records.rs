use markhor_contract::git_status::{ChecksSummary, PrState};
use markhor_contract::pull_request_list::{PrList, PrListRow};

use crate::pullrequest::pullrequest_stack::{PullRequestStackPlace, place_of};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum PullRequestState {
    Open,
    Draft,
    Merged,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum PullRequestChecks {
    Passing,
    Failing,
    Pending,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PullRequestRow {
    pub number: u64,
    pub url: String,
    pub title: String,
    pub author: String,
    pub state: PullRequestState,
    /* none when unknown or repo has none */
    pub checks: Option<PullRequestChecks>,
    /* none when not stacked */
    pub stack: Option<PullRequestStackPlace>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PullRequestList {
    pub repo: String,
    pub rows: Vec<PullRequestRow>,
    /* pass back to load the next page */
    pub next_cursor: Option<String>,
}

pub fn state_of(state: PrState) -> PullRequestState {
    match state {
        PrState::Open => PullRequestState::Open,
        PrState::Draft => PullRequestState::Draft,
        PrState::Merged => PullRequestState::Merged,
        PrState::Closed => PullRequestState::Closed,
    }
}

pub fn checks_of(checks: Option<ChecksSummary>) -> Option<PullRequestChecks> {
    match checks? {
        ChecksSummary::Passing => Some(PullRequestChecks::Passing),
        ChecksSummary::Failing => Some(PullRequestChecks::Failing),
        ChecksSummary::Pending => Some(PullRequestChecks::Pending),
        ChecksSummary::NoChecks => None,
    }
}

impl From<PrListRow> for PullRequestRow {
    fn from(row: PrListRow) -> Self {
        /* draft flag beats a stale open state */
        let state = match (row.draft, state_of(row.state)) {
            (true, PullRequestState::Open) => PullRequestState::Draft,
            (_, state) => state,
        };

        Self {
            number: row.number,
            url: row.url,
            title: row.title,
            author: row.author,
            state,
            checks: checks_of(row.checks),
            stack: None,
        }
    }
}

impl From<PrList> for PullRequestList {
    fn from(list: PrList) -> Self {
        let stacks = list.stacks;
        let rows = list.rows.into_iter().map(|row| {
            let mut row = PullRequestRow::from(row);

            row.stack = place_of(&stacks, row.number);
            row
        });

        Self {
            repo: list.repo,
            next_cursor: list.next_cursor,
            rows: rows.collect(),
        }
    }
}

#[cfg(test)]
#[path = "pullrequest-records-tests.rs"]
mod tests;
