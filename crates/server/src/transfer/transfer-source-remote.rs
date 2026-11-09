use std::path::Path;

use crate::git::command::{READ_STEP, Tool, run};
use crate::git::repo::git;
use crate::op_error::OpError;
use crate::transfer::remote::remote_key;

pub struct Candidate {
    pub name: String,
    pub key: Option<String>,
    pub has_branch: bool,
}

/* remotes holding the branch, else all; one repo or ask */
pub fn pick_remote(candidates: &[Candidate]) -> Result<String, String> {
    let holding: Vec<&Candidate> = candidates.iter().filter(|c| c.has_branch).collect();
    let pool: Vec<&Candidate> = match holding.is_empty() {
        true => candidates.iter().collect(),
        false => holding,
    };

    if let Some(first) = pool.first()
        && first.key.is_some()
        && pool.iter().all(|candidate| candidate.key == first.key)
    {
        return Ok(first.name.clone());
    }

    let names: Vec<&str> = pool.iter().map(|c| c.name.as_str()).collect();

    Err(format!(
        "This repo has several remotes ({}) and the branch tracks none; \
         run git branch --set-upstream-to with the one to move by",
        names.join(", ")
    ))
}

async fn has_branch(cwd: &Path, remote: &str, branch: &str) -> Result<bool, OpError> {
    let reference = format!("refs/remotes/{remote}/{branch}");
    let args = ["show-ref", "--verify", "-q", &reference];

    Ok(run(Tool::Git, cwd, &args, READ_STEP).await?.success)
}

/* Err: why none; reads remote names and urls only */
pub async fn resolve_remote(cwd: &Path, branch: &str) -> Result<Result<String, String>, OpError> {
    let listed = git(cwd, &["remote"]).await?;
    let mut candidates = Vec::new();

    for name in listed.lines().filter(|line| !line.is_empty()) {
        let url = git(cwd, &["remote", "get-url", name]).await?;

        candidates.push(Candidate {
            name: name.to_owned(),
            key: remote_key(&url),
            has_branch: has_branch(cwd, name, branch).await?,
        });
    }

    Ok(pick_remote(&candidates))
}

#[cfg(test)]
#[path = "transfer-source-remote-tests.rs"]
mod tests;
