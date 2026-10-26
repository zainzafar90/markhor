use std::path::Path;
use std::time::Duration;

use zenro_contract::pull_request_write::PrWrite;

use crate::op_error::OpError;
use crate::pull_request::gh::GH_DEADLINE;
use crate::pull_request::write_payload as payload;
use crate::pull_request::write_run::{REVIEW_DEADLINE, gh_write};
use crate::pull_request::write_stop::WriteStop;

const GRAPHQL: [&str; 4] = ["api", "graphql", "--input", "-"];

pub struct Target<'a> {
    pub dir: &'a Path,
    pub number: u64,
    pub repo: &'a str,
    pub head: &'a str,
}

/* the repo name joins a path, so it must be plain */
pub fn repo_ok(repo: &str) -> bool {
    let plain = |part: &str| {
        !part.is_empty()
            && !part.starts_with('.')
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    };

    repo.split_once('/')
        .is_some_and(|(owner, name)| plain(owner) && plain(name))
}

fn rest_path(target: &Target<'_>, tail: &str) -> Result<String, OpError> {
    if !repo_ok(target.repo) {
        return Err(OpError::invalid("the repository name is not plain"));
    }

    Ok(format!(
        "repos/{}/pulls/{}{tail}",
        target.repo, target.number
    ))
}

async fn with_stdin(
    target: &Target<'_>,
    args: &[&str],
    body: Vec<u8>,
    deadline: Duration,
) -> Result<(), WriteStop> {
    Ok(gh_write(target.dir, args, Some(body), deadline).await?)
}

async fn bare(target: &Target<'_>, args: &[&str]) -> Result<(), WriteStop> {
    Ok(gh_write(target.dir, args, None, GH_DEADLINE).await?)
}

/* one fixed argv per kind; text goes on stdin */
pub async fn send(target: &Target<'_>, write: &PrWrite) -> Result<(), WriteStop> {
    let number = target.number.to_string();

    match write {
        PrWrite::Comment { body } => {
            let args = ["pr", "comment", number.as_str(), "--body-file", "-"];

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
            let path = rest_path(target, "/reviews")?;
            let args = ["api", path.as_str(), "--method", "POST", "--input", "-"];
            let body = payload::review(target.head, *verdict, summary.as_deref(), comments)?;

            with_stdin(target, &args, body, REVIEW_DEADLINE).await
        }
        PrWrite::Edit { title, body } => {
            let path = rest_path(target, "")?;
            let args = ["api", path.as_str(), "--method", "PATCH", "--input", "-"];
            let body = payload::edit(title.as_deref(), body.as_deref())?;

            with_stdin(target, &args, body, GH_DEADLINE).await
        }
        PrWrite::Ready { ready: true } => bare(target, &["pr", "ready", &number]).await,
        PrWrite::Ready { ready: false } => bare(target, &["pr", "ready", &number, "--undo"]).await,
        PrWrite::Open { open } => {
            let verb = if *open { "reopen" } else { "close" };

            bare(target, &["pr", verb, &number]).await
        }
        PrWrite::Rerun {} => Err(OpError::invalid("a re-run is started from the checks").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repo_name_is_owner_slash_name_of_plain_characters() {
        assert!(repo_ok("zain/site"));
        assert!(repo_ok("a.b/c_d-e"));
        assert!(!repo_ok("zain"));
        assert!(!repo_ok("zain/site/extra"));
        assert!(!repo_ok("../etc"));
        assert!(!repo_ok("zain/si te"));
        assert!(!repo_ok("/site"));
    }
}
