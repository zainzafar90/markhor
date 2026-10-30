use markhor_contract::checkpoint::{ChangeKind, FileChange};
use markhor_contract::git::{DIFF_FILE_CAP, DIFF_FILE_PATCH_CAP_BYTES, DiffFileStatus};
use markhor_contract::turn_diff::TurnFile;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::summary::Summary;
use crate::git::command::ToolError;

/* the blob a whole-file add or delete shows in full */
fn whole_file(change: &FileChange, from: &str, to: &str) -> Option<String> {
    let tree = match change.kind {
        ChangeKind::Added => to,
        ChangeKind::Deleted => from,
        ChangeKind::Modified | ChangeKind::Renamed => return None,
    };

    /* the batch protocol is one spec per line */
    (!change.path.contains('\n')).then(|| format!("{tree}:{}", change.path))
}

/* object sizes in the order asked; None for a missing blob */
async fn blob_sizes(
    env: &GitEnv,
    specs: &[String],
    deadline: Deadline,
) -> Result<Vec<Option<u64>>, ToolError> {
    if specs.is_empty() {
        return Ok(Vec::new());
    }

    let args = ["cat-file", "--batch-check=%(objectsize)"];
    let out = env
        .ok(&args, Some(specs.join("\n").into_bytes()), deadline)
        .await?;

    Ok(String::from_utf8_lossy(&out)
        .lines()
        .map(|line| line.parse().ok())
        .collect())
}

fn status_of(kind: ChangeKind) -> DiffFileStatus {
    match kind {
        ChangeKind::Added => DiffFileStatus::Added,
        ChangeKind::Modified => DiffFileStatus::Modified,
        ChangeKind::Deleted => DiffFileStatus::Deleted,
        ChangeKind::Renamed => DiffFileStatus::Renamed,
    }
}

fn lines(count: u64) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/* the first files by path order, no patches; binary and oversized say so up front */
pub async fn turn_files(
    env: &GitEnv,
    from: &str,
    to: &str,
    summary: &Summary,
    deadline: Deadline,
) -> Result<Vec<TurnFile>, ToolError> {
    let shown = &summary.changes[..summary.changes.len().min(DIFF_FILE_CAP)];
    let asked: Vec<Option<String>> = shown
        .iter()
        .map(|change| {
            let text = !summary.binary.contains(&change.path);

            text.then(|| whole_file(change, from, to)).flatten()
        })
        .collect();
    let specs: Vec<String> = asked.iter().flatten().cloned().collect();
    let mut sizes = blob_sizes(env, &specs, deadline).await?.into_iter();

    Ok(shown
        .iter()
        .zip(asked)
        .map(|(change, ask)| {
            let binary = summary.binary.contains(&change.path);
            let size = ask.and_then(|_| sizes.next().flatten());

            TurnFile {
                path: change.path.clone(),
                old_path: change.from.clone(),
                status: status_of(change.kind),
                additions: (!binary).then(|| lines(change.added)),
                deletions: (!binary).then(|| lines(change.deleted)),
                binary,
                too_large: size.is_some_and(|bytes| bytes > DIFF_FILE_PATCH_CAP_BYTES),
            }
        })
        .collect())
}
