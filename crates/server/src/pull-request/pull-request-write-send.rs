use std::time::Duration;

use markhor_contract::pull_request_write::PrWrite;

use crate::op_error::OpError;
use crate::pull_request::gh::GH_DEADLINE;
use crate::pull_request::repo::Scope;
use crate::pull_request::write_payload as payload;
use crate::pull_request::write_run::{REVIEW_DEADLINE, gh_write};
use crate::pull_request::write_stop::WriteStop;

const GRAPHQL: [&str; 4] = ["api", "graphql", "--input", "-"];

pub struct Target<'a> {
    pub scope: Scope<'a>,
    pub number: u64,
    pub head: &'a str,
}

/* repo came from the remote and passed repo_ok */
fn rest_path(target: &Target<'_>, tail: &str) -> String {
    format!("repos/{}/pulls/{}{tail}", target.scope.repo, target.number)
}

async fn with_stdin(
    target: &Target<'_>,
    args: &[&str],
    body: Vec<u8>,
    deadline: Duration,
) -> Result<(), WriteStop> {
    Ok(gh_write(target.scope.dir, args, Some(body), deadline).await?)
}

async fn bare(target: &Target<'_>, args: &[&str]) -> Result<(), WriteStop> {
    Ok(gh_write(target.scope.dir, args, None, GH_DEADLINE).await?)
}

/* one fixed argv per kind; text on stdin */
pub async fn send(target: &Target<'_>, write: &PrWrite) -> Result<(), WriteStop> {
    let number = target.number.to_string();
    let repo = target.scope.repo;

    match write {
        PrWrite::Comment { body } => {
            let args = [
                "pr",
                "comment",
                number.as_str(),
                "--body-file",
                "-",
                "--repo",
                repo,
            ];

            with_stdin(target, &args, body.clone().into_bytes(), GH_DEADLINE).await
        }
        PrWrite::Reply { thread_id, body } => {
            let body = payload::reply(thread_id, body)?;

            with_stdin(target, &GRAPHQL, body, GH_DEADLINE).await
        }
        PrWrite::Resolve {
            thread_id,
            resolved,
        } => {
            let body = payload::resolve(thread_id, *resolved)?;

            with_stdin(target, &GRAPHQL, body, GH_DEADLINE).await
        }
        PrWrite::Review {
            verdict,
            summary,
            comments,
        } => {
            let path = rest_path(target, "/reviews");
            let args = ["api", path.as_str(), "--method", "POST", "--input", "-"];
            let body = payload::review(target.head, *verdict, summary.as_deref(), comments)?;

            with_stdin(target, &args, body, REVIEW_DEADLINE).await
        }
        PrWrite::Edit { title, body } => {
            let path = rest_path(target, "");
            let args = ["api", path.as_str(), "--method", "PATCH", "--input", "-"];
            let body = payload::edit(title.as_deref(), body.as_deref())?;

            with_stdin(target, &args, body, GH_DEADLINE).await
        }
        PrWrite::Ready { ready } => {
            let mut args = vec!["pr", "ready", number.as_str()];

            if !*ready {
                args.push("--undo");
            }

            args.extend(["--repo", repo]);

            bare(target, &args).await
        }
        PrWrite::Open { open } => {
            let verb = if *open { "reopen" } else { "close" };

            bare(target, &["pr", verb, number.as_str(), "--repo", repo]).await
        }
        PrWrite::Rerun {} => Err(OpError::invalid("a re-run is started from the checks").into()),
        PrWrite::React { .. }
        | PrWrite::Reaction { .. }
        | PrWrite::EditComment { .. }
        | PrWrite::UpdateBranch {}
        | PrWrite::DeleteBranch {}
        | PrWrite::Revert {}
        | PrWrite::ApproveWorkflows {}
        | PrWrite::Labels { .. }
        | PrWrite::Reviewers { .. }
        | PrWrite::AutoMerge { .. } => Err(OpError::invalid("that write has its own path").into()),
    }
}
