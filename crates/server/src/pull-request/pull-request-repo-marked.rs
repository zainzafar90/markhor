/* ported from T3 Code (MIT): packages/source-control-github/src/server/gitHubRepositoryResolution.ts */
use std::path::Path;

use crate::git::command::{READ_STEP, Tool, run};
use crate::op_error::OpError;
use crate::pull_request::repo::repo_ok;

/* gh's own default mark on a remote */
#[derive(Debug, PartialEq, Eq)]
pub struct Marked {
    pub remote: String,
    pub repo: Option<String>,
}

/* a mark naming a missing remote is stale */
pub fn parse_marks(config: &str, remotes: &[&str]) -> Result<Option<Marked>, OpError> {
    let mut found: Vec<Marked> = Vec::new();

    for line in config.lines() {
        let Some((key, value)) = line.trim().split_once(char::is_whitespace) else {
            continue;
        };
        let Some(remote) = key
            .strip_prefix("remote.")
            .and_then(|rest| rest.strip_suffix(".gh-resolved"))
        else {
            continue;
        };

        if !remotes.contains(&remote) {
            continue;
        }

        let repo = match value.trim() {
            "base" => None,
            named if repo_ok(named) => Some(named.to_owned()),
            _ => {
                return Err(OpError::invalid(
                    "gh's default repository mark is malformed",
                ));
            }
        };

        found.push(Marked {
            remote: remote.to_owned(),
            repo,
        });
    }

    if found.len() > 1 {
        return Err(OpError::invalid(
            "several remotes are marked as the gh default repository",
        ));
    }

    Ok(found.pop())
}

pub async fn marked_remote(dir: &Path, remotes: &[&str]) -> Result<Option<Marked>, OpError> {
    let args = ["config", "--get-regexp", r"^remote\..*\.gh-resolved$"];
    let read = run(Tool::Git, dir, &args, READ_STEP).await?;

    /* exit 1 means no mark */
    if !read.success {
        return Ok(None);
    }

    parse_marks(&read.stdout, remotes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_base_mark_picks_its_remote() {
        let config = "remote.fork.gh-resolved base\nremote.up.url x\n";
        let marked = parse_marks(config, &["fork", "up"]).unwrap().unwrap();

        assert_eq!(marked.remote, "fork");
        assert_eq!(marked.repo, None);
    }

    #[test]
    fn a_named_mark_carries_its_repo() {
        let marked = parse_marks("remote.a.b.gh-resolved zain/site", &["a.b"])
            .unwrap()
            .unwrap();

        assert_eq!(marked.repo.as_deref(), Some("zain/site"));
    }

    #[test]
    fn stale_marks_are_ignored_and_two_live_marks_are_ambiguous() {
        assert_eq!(
            parse_marks("remote.gone.gh-resolved base", &["origin"]).unwrap(),
            None
        );

        let two = "remote.a.gh-resolved base\nremote.b.gh-resolved base";

        assert!(parse_marks(two, &["a", "b"]).is_err());
        assert!(parse_marks("remote.a.gh-resolved ../x", &["a"]).is_err());
    }
}
