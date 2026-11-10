use std::path::Path;

use markhor_contract::pull_request_conversation::{PrReview, PrReviewVerdict};
use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};
use serde::Deserialize;

use crate::pull_request::gitlab_args::{GitlabProject, api_args};
use crate::pull_request::gitlab_read::read_json;
use crate::pull_request::gitlab_sections::encoded;
use crate::pull_request::json::unreadable;
use crate::pull_request::text::clean;

const NAME_CAP: usize = 200;

pub fn approvals_path(project: &str, number: u64) -> String {
    format!(
        "projects/{}/merge_requests/{number}/approvals",
        encoded(project)
    )
}

#[derive(Deserialize)]
struct User {
    id: u64,
    username: String,
}

#[derive(Deserialize)]
struct Approver {
    user: User,
}

#[derive(Deserialize)]
struct Approvals {
    #[serde(default)]
    approved_by: Vec<Approver>,
}

/* the endpoint carries no approval time */
pub fn reviews_of(text: &str) -> Result<Vec<PrReview>, PrFailure> {
    let approvals: Approvals =
        serde_json::from_str(text).map_err(|error| unreadable("mr approvals", error))?;

    Ok(approvals
        .approved_by
        .into_iter()
        .map(|approver| PrReview {
            id: format!("approval-{}", approver.user.id),
            author: clean(&approver.user.username, NAME_CAP).0,
            bot: false,
            verdict: PrReviewVerdict::Approved,
            body: String::new(),
            body_cut: false,
            submitted_at: String::new(),
            reactions: Vec::new(),
        })
        .collect())
}

pub async fn approvals(
    dir: &Path,
    project: &GitlabProject,
    number: u64,
) -> Result<Vec<PrReview>, PrFailure> {
    let path = approvals_path(&project.path, number);

    reviews_or_none(read_json(dir, &api_args(project, path)).await)
}

/* a tier without approvals answers not found */
pub fn reviews_or_none(read: Result<String, PrFailure>) -> Result<Vec<PrReview>, PrFailure> {
    match read {
        Err(failed) if failed.class == PrFailureClass::PrNotFound => Ok(Vec::new()),
        other => reviews_of(&other?),
    }
}
