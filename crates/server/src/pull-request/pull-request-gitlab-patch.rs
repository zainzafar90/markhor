use std::path::Path;

use markhor_contract::git::DiffPatch;
use markhor_contract::pull_request_facts::PrFailure;

use crate::git::diff_parse::PatchBudget;
use crate::pull_request::deadline::within;
use crate::pull_request::gh::GH_DEADLINE;
use crate::pull_request::gitlab_args::{GitlabProject, api_args};
use crate::pull_request::gitlab_files::{Change, changes_of, path_of};
use crate::pull_request::gitlab_read::{DIFF_CAP, read_capped, view};
use crate::pull_request::gitlab_sections::diffs_path;
use crate::pull_request::json::unreadable;
use crate::pull_request::read_diff::PatchRead;

/* same stale-head failure as the files read */
pub async fn require_head(
    dir: &Path,
    project: &GitlabProject,
    number: u64,
    head: &str,
) -> Result<(), PrFailure> {
    if view(dir, project, number).await?.head_sha == head {
        return Ok(());
    }

    Err(unreadable("mr diffs", "head moved while reading"))
}

fn settle(change: &Change, budget: &mut PatchBudget) -> DiffPatch {
    let bytes = change.diff.len() as u64;

    if change.too_large || change.collapsed {
        return DiffPatch::TooLarge { bytes };
    }

    budget.settle(Some(change.diff.clone()), bytes, false)
}

/* budget spans files in order */
pub fn patch_of(text: &str, path: &str) -> Result<Option<DiffPatch>, PrFailure> {
    let mut budget = PatchBudget::default();
    let mut found = None;

    for change in changes_of(text)? {
        let patch = settle(&change, &mut budget);

        if found.is_none() && path_of(&change) == path {
            found = Some(patch);
        }
    }

    Ok(found)
}

pub async fn patch(
    dir: &Path,
    project: &GitlabProject,
    number: u64,
    path: &str,
    head: &str,
) -> Result<PatchRead, PrFailure> {
    within(read_patch(dir, project, number, path, head), GH_DEADLINE).await
}

async fn read_patch(
    dir: &Path,
    project: &GitlabProject,
    number: u64,
    path: &str,
    head: &str,
) -> Result<PatchRead, PrFailure> {
    let header = view(dir, project, number).await?;

    if header.head_sha != head {
        return Ok(PatchRead::HeadMoved);
    }

    let args = api_args(project, diffs_path(&project.path, number));
    let text = read_capped(dir, &args, DIFF_CAP).await?;
    let after = view(dir, project, number).await?;

    if after.head_sha != head {
        return Ok(PatchRead::HeadMoved);
    }

    Ok(match patch_of(&text, path)? {
        Some(patch) => PatchRead::Found {
            patch,
            repo: header.repo,
        },
        None => PatchRead::NoFile,
    })
}

#[cfg(test)]
mod tests {
    use markhor_contract::git::DiffPatch;

    use super::patch_of;

    const DIFFS: &str = r#"[
     {"old_path":"a.rs","new_path":"a.rs","diff":"@@ -1 +1 @@\n-x\n+y\n"},
     {"old_path":"d.rs","new_path":"d.rs","deleted_file":true,"diff":"@@ -1 +0,0 @@\n-gone\n"},
     {"old_path":"big.rs","new_path":"big.rs","new_file":true,"diff":"","too_large":true}
    ]"#;

    #[test]
    fn patch_is_found_by_path_and_withheld_diffs_are_too_large() {
        let text = |path| match patch_of(DIFFS, path).unwrap() {
            Some(DiffPatch::Text { text }) => text,
            Some(DiffPatch::TooLarge { .. }) => "large".to_owned(),
            other => panic!("{other:?}"),
        };

        assert!(text("a.rs").contains("+y"));
        assert!(text("d.rs").contains("-gone"));
        assert_eq!(text("big.rs"), "large");
        assert!(patch_of(DIFFS, "nope.rs").unwrap().is_none());
        assert!(patch_of("not json", "a.rs").is_err());
    }
}
