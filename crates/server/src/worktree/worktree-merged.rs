use std::path::Path;

use serde::Deserialize;
use zenro_contract::worktree::Worktree;

use crate::git::command::{READ_STEP, Tool, run};
use crate::git::repo::{commit_of, merged_into_base};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PrFacts {
    state: String,
    head_ref_oid: String,
    base_ref_name: String,
}

/* a squash merge leaves no ancestor; the PR's head sha stands in */
fn pr_covers_worktree(pr: &PrFacts, local_head: &str, base_branch: &str) -> bool {
    let base_matches =
        base_branch == pr.base_ref_name || base_branch.ends_with(&format!("/{}", pr.base_ref_name));

    pr.state == "MERGED" && pr.head_ref_oid == local_head && base_matches
}

/* ancestor of base, or its PR merged with this exact head */
pub async fn is_merged(worktree: &Worktree) -> bool {
    let dir = Path::new(&worktree.path);
    let local = merged_into_base(
        dir,
        &worktree.branch,
        &worktree.base_branch,
        &worktree.base_commit,
    )
    .await;

    if matches!(local, Ok(true)) {
        return true;
    }

    pr_merged(dir, worktree).await
}

async fn pr_merged(dir: &Path, worktree: &Worktree) -> bool {
    let Some(number) = worktree.pr_number else {
        return false;
    };
    let number = number.to_string();
    let args = [
        "pr",
        "view",
        &number,
        "--json",
        "state,headRefOid,baseRefName",
    ];
    let output = match run(Tool::Gh, dir, &args, READ_STEP).await {
        Ok(output) if output.success => output,
        Ok(_) => return false,
        Err(error) => {
            tracing::info!(%error, "could not ask gh whether the PR merged");

            return false;
        }
    };
    let Ok(pr) = serde_json::from_str::<PrFacts>(&output.stdout) else {
        return false;
    };
    let Ok(head) = commit_of(dir, &worktree.branch).await else {
        return false;
    };

    pr_covers_worktree(&pr, &head, &worktree.base_branch)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr(state: &str, head: &str, base: &str) -> PrFacts {
        PrFacts {
            state: state.to_owned(),
            head_ref_oid: head.to_owned(),
            base_ref_name: base.to_owned(),
        }
    }

    #[test]
    fn a_merged_pr_counts_only_for_the_same_head_and_base() {
        assert!(pr_covers_worktree(
            &pr("MERGED", "abc", "main"),
            "abc",
            "main"
        ));
        assert!(pr_covers_worktree(
            &pr("MERGED", "abc", "main"),
            "abc",
            "origin/main"
        ));
        assert!(!pr_covers_worktree(
            &pr("MERGED", "abc", "main"),
            "def",
            "main"
        ));
        assert!(!pr_covers_worktree(
            &pr("OPEN", "abc", "main"),
            "abc",
            "main"
        ));
        assert!(!pr_covers_worktree(
            &pr("MERGED", "abc", "dev"),
            "abc",
            "main"
        ));
    }
}
