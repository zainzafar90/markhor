use std::path::Path;

use markhor_contract::git::DiffFileStatus;
use markhor_contract::git_action::{GitActionKind, GitActionReply, GitCommitBody, GitPhase};
use markhor_contract::git_status::GitChangedFile;
use markhor_contract::ids::ConversationId;

use crate::git::action_run::git_step;
use crate::git::branch_guard::settle_branch;
use crate::git::chat::GitCtx;
use crate::git::message::{checked_message, template_for};
use crate::git::progress::phase;
use crate::git::reply::{action_reply, with_commit};
use crate::git::repo::{commit_of, require_repo};
use crate::git::signing::require_signable;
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
    let reply = |done: bool, branch: Option<String>| {
        action_reply(ctx.env(), id, GitActionKind::Commit, done, branch)
    };

    if chosen.is_empty() {
        return Ok(reply(false, facts.branch.clone()));
    }

    require_signable(&dir).await?;

    let answer = (body.confirmed, body.branch_off);
    let branch = settle_branch(ctx, &chat, &dir, &facts, GitActionKind::Commit, answer).await?;
    let text = message.unwrap_or_else(|| template_for(&chat.title, &chosen));
    let everything = body.files.is_none();
    let work = commit_files(&dir, &text, &chosen, everything);

    phase(ctx.store, id, GitActionKind::Commit, GitPhase::Commit, work).await?;

    Ok(with_commit(
        reply(true, Some(branch)),
        commit_of(&dir, "HEAD").await?,
    ))
}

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

/* rename needs both ends, or the delete stays */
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
            submodule: false,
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
