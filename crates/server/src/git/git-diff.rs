use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, params};
use zenro_contract::git::{
    DIFF_FILE_CAP, DIFF_FILE_PATCH_CAP_BYTES, DiffFile, DiffFileStatus, DiffPatch, DiffReply,
};
use zenro_contract::ids::ConversationId;

use crate::git::command::{READ_STEP, Tool, ToolError, failure, run};
use crate::git::diff_parse::{Changed, PatchBudget, added_patch, parse_name_status, parse_numstat};
use crate::git::diff_stream::{EXCLUDE_WORKTREES, stream_patches};
use crate::git::repo::{current_branch, git, has_remote, require_repo};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::row::live_worktree_of;

const MAX_COUNTED_UNTRACKED: u64 = 16 * 1024 * 1024;

/* working tree against merge-base; never stored */
pub async fn chat_diff(
    store: &Store,
    conversation_id: ConversationId,
) -> Result<DiffReply, OpError> {
    let (cwd, base_branch) = store
        .read(move |conn| {
            let cwd: Option<String> = conn
                .query_row(
                    "SELECT cwd FROM conversations WHERE conversation_id = ?1",
                    params![conversation_id.to_string()],
                    |row| row.get(0),
                )
                .optional()?;
            let cwd = cwd.ok_or_else(|| OpError::not_found("conversation not found"))?;
            let base = live_worktree_of(conn, conversation_id)?.map(|record| record.base_branch);

            Ok((PathBuf::from(cwd), base))
        })
        .await?;

    require_repo(&cwd).await?;

    let branch = current_branch(&cwd).await?;
    let base_branch = base_branch
        .or_else(|| branch.clone())
        .unwrap_or_else(|| "HEAD".to_owned());
    let base_commit = git(&cwd, &["merge-base", "HEAD", &base_branch]).await?;
    let has_remote = has_remote(&cwd).await?;
    let (files, truncated) = diff_files(&cwd, &base_commit).await?;

    Ok(DiffReply {
        environment_id: store.meta().environment_id,
        conversation_id,
        branch,
        base_branch,
        base_commit,
        has_remote,
        files,
        truncated,
    })
}

async fn diff_files(dir: &Path, base: &str) -> Result<(Vec<DiffFile>, bool), OpError> {
    let changed = parse_name_status(&raw(dir, &["diff", "-M", "--name-status", "-z", base]).await?);
    let counts = parse_numstat(&raw(dir, &["diff", "-M", "--numstat", "-z", base]).await?);
    let untracked = raw(dir, &["ls-files", "--others", "--exclude-standard", "-z"]).await?;
    let untracked: Vec<&str> = untracked
        .split('\0')
        .filter(|path| !path.is_empty())
        .collect();
    let truncated = changed.len() + untracked.len() > DIFF_FILE_CAP;
    let sections = stream_patches(dir, base, DIFF_FILE_CAP).await?;
    let mut budget = PatchBudget::default();
    let mut files = Vec::new();

    for (index, change) in changed.into_iter().take(DIFF_FILE_CAP).enumerate() {
        let counts = counts.get(index).copied().flatten();
        let section = sections.get(index);
        let binary = counts.is_none() || section.is_some_and(|section| section.binary);
        let patch = match section {
            Some(section) => budget.settle(section.text.clone(), section.bytes, binary),
            None => budget.settle(None, 0, binary),
        };

        files.push(tracked_file(change, counts, binary, patch));
    }

    for path in untracked.into_iter().take(DIFF_FILE_CAP - files.len()) {
        files.push(untracked_file(dir, path, &mut budget));
    }

    Ok((files, truncated))
}

fn tracked_file(
    change: Changed,
    counts: Option<(u32, u32)>,
    binary: bool,
    patch: DiffPatch,
) -> DiffFile {
    let counts = if binary { None } else { counts };

    DiffFile {
        path: change.path,
        old_path: change.old_path,
        status: change.status,
        additions: counts.map(|(added, _)| added),
        deletions: counts.map(|(_, deleted)| deleted),
        patch,
    }
}

/* untracked files count as added */
fn untracked_file(dir: &Path, path: &str, budget: &mut PatchBudget) -> DiffFile {
    let full = dir.join(path);
    let size = std::fs::symlink_metadata(&full)
        .ok()
        .filter(|meta| meta.is_file())
        .map(|meta| meta.len());
    let content = size
        .filter(|size| *size <= MAX_COUNTED_UNTRACKED)
        .and_then(|_| std::fs::read(&full).ok());
    let (patch, additions) = match (size, content.as_deref().map(added_patch)) {
        (_, Some(Some((text, lines)))) => {
            let bytes = text.len() as u64;

            (budget.settle(Some(text), bytes, false), Some(lines))
        }
        (Some(size), None) if size > DIFF_FILE_PATCH_CAP_BYTES => {
            (DiffPatch::TooLarge { bytes: size }, None)
        }
        _ => (DiffPatch::Binary, None),
    };

    DiffFile {
        path: path.to_owned(),
        old_path: None,
        status: DiffFileStatus::Added,
        deletions: additions.map(|_| 0),
        additions,
        patch,
    }
}

/* untrimmed stdout over the worktree-less pathspec */
async fn raw(dir: &Path, args: &[&str]) -> Result<String, ToolError> {
    let args: Vec<&str> = args
        .iter()
        .copied()
        .chain(["--", ".", EXCLUDE_WORKTREES])
        .collect();
    let output = run(Tool::Git, dir, &args, READ_STEP).await?;

    if !output.success {
        return Err(failure(Tool::Git, &args, &output));
    }

    Ok(output.stdout)
}
