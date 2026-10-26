use std::path::Path;

use zenro_contract::git::DiffFileStatus;
use zenro_contract::git_action::{GitActionKind, GitActionReply, GitCommitBody, GitPhase};
use zenro_contract::git_status::GitChangedFile;
use zenro_contract::ids::ConversationId;

use crate::git::action_run::git_step;
use crate::git::branch_guard::settle_branch;
use crate::git::chat::GitCtx;
use crate::git::message::{checked_message, template_for};
use crate::git::progress::phase;
use crate::git::repo::{commit_of, require_repo};
use crate::git::status::read_status;
use crate::op_error::OpError;

pub async fn commit_action(
    ctx: GitCtx<'_>,
    id: ConversationId,
    body: GitCommitBody,
) -> Result<GitActionReply, OpError> {
    let message = checked_message(body.message)?;
    let (chat, _guard) = ctx.begin(id).await?;
    let dir = chat.folder();

    require_repo(&dir).await?;

    let facts = read_status(&dir).await?;
    let chosen = select(&facts.files, body.files.as_deref())?;
    let reply = |done: bool, branch: Option<String>, commit: Option<String>| GitActionReply {
        environment_id: ctx.env(),
        conversation_id: id,
        action: GitActionKind::Commit,
        done,
        branch,
        commit,
        pr_url: None,
        pr_number: None,
    };

    if chosen.is_empty() {
        return Ok(reply(false, facts.branch.clone(), None));
    }

    let answer = (body.confirmed, body.branch_off);
    let branch = settle_branch(ctx, &chat, &dir, &facts, GitActionKind::Commit, answer).await?;
    let text = message.unwrap_or_else(|| template_for(&chat.title, &chosen));
    let everything = body.files.is_none();
    let work = commit_files(&dir, &text, &chosen, everything);

    phase(ctx.store, id, GitActionKind::Commit, GitPhase::Commit, work).await?;

    Ok(reply(
        true,
        Some(branch),
        Some(commit_of(&dir, "HEAD").await?),
    ))
}

/* every change, or only the paths the user ticked */
fn select(
    changed: &[GitChangedFile],
    wanted: Option<&[String]>,
) -> Result<Vec<GitChangedFile>, OpError> {
    let Some(wanted) = wanted else {
        return Ok(changed.to_vec());
    };

    if wanted.is_empty() {
        return Err(OpError::invalid("pick at least one file to commit"));
    }

    wanted
        .iter()
        .map(|path| {
            changed
                .iter()
                .find(|file| &file.path == path)
                .cloned()
                .ok_or_else(|| OpError::invalid(format!("{path} is not among the changes")))
        })
        .collect()
}

async fn commit_files(
    dir: &Path,
    message: &str,
    chosen: &[GitChangedFile],
    everything: bool,
) -> Result<(), OpError> {
    if everything {
        git_step(dir, &["add", "-A"]).await?;
        git_step(dir, &["commit", "-q", "-m", message]).await?;

        return Ok(());
    }

    let paths = pathspec(chosen);
    let add: Vec<&str> = ["--literal-pathspecs", "add", "-A", "--"]
        .into_iter()
        .chain(paths.iter().map(String::as_str))
        .collect();
    let commit: Vec<&str> = ["--literal-pathspecs", "commit", "-q", "-m", message, "--"]
        .into_iter()
        .chain(paths.iter().map(String::as_str))
        .collect();

    git_step(dir, &add).await?;
    git_step(dir, &commit).await?;

    Ok(())
}

/* a rename needs both ends, or the delete stays behind */
fn pathspec(chosen: &[GitChangedFile]) -> Vec<String> {
    chosen
        .iter()
        .flat_map(|file| {
            let old = (file.status == DiffFileStatus::Renamed)
                .then(|| file.old_path.clone())
                .flatten();

            std::iter::once(file.path.clone()).chain(old)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, old: Option<&str>, status: DiffFileStatus) -> GitChangedFile {
        GitChangedFile {
            path: path.to_owned(),
            old_path: old.map(str::to_owned),
            status,
        }
    }

    #[test]
    fn select_refuses_a_path_that_is_not_changed() {
        let changed = vec![file("a.ts", None, DiffFileStatus::Modified)];

        assert!(select(&changed, Some(&["../etc/passwd".to_owned()])).is_err());
        assert_eq!(
            select(&changed, Some(&["a.ts".to_owned()])).unwrap().len(),
            1
        );
        assert_eq!(select(&changed, None).unwrap().len(), 1);
    }

    #[test]
    fn a_rename_commits_both_paths() {
        let renamed = file("new.rs", Some("old.rs"), DiffFileStatus::Renamed);

        assert_eq!(pathspec(&[renamed]), ["new.rs", "old.rs"]);
    }
}
