use markhor_contract::checkpoint::{ChangeKind, FileChange};
use markhor_contract::git::{DIFF_FILE_CAP, DIFF_FILE_PATCH_CAP_BYTES, DiffFileStatus};
use markhor_contract::turn_diff::TurnFile;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::name_bytes::from_hex;
use crate::checkpoint::summary::Summary;
use crate::git::command::ToolError;

fn whole_file(change: &FileChange, from: &str, to: &str) -> Option<Vec<u8>> {
    let tree = match change.kind {
        ChangeKind::Added => to,
        ChangeKind::Deleted => from,
        ChangeKind::Modified | ChangeKind::Renamed => return None,
    };
    let mut spec = format!("{tree}:").into_bytes();

    match &change.path_hex {
        Some(hex) => spec.extend(from_hex(hex)?),
        None => spec.extend(change.path.as_bytes()),
    }

    /* the batch protocol is one spec per line */
    (!spec.contains(&b'\n')).then_some(spec)
}

/* sizes in request order; None for missing blob */
async fn blob_sizes(
    env: &GitEnv,
    specs: &[Vec<u8>],
    deadline: Deadline,
) -> Result<Vec<Option<u64>>, ToolError> {
    if specs.is_empty() {
        return Ok(Vec::new());
    }

    let args = ["cat-file", "--batch-check=%(objectsize)"];
    let out = env.ok(&args, Some(specs.join(&b'\n')), deadline).await?;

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

/* first files by path; no patches; binary flagged */
pub async fn turn_files(
    env: &GitEnv,
    from: &str,
    to: &str,
    summary: &Summary,
    deadline: Deadline,
) -> Result<Vec<TurnFile>, ToolError> {
    let shown = &summary.changes[..summary.changes.len().min(DIFF_FILE_CAP)];
    let asked: Vec<Option<Vec<u8>>> = shown
        .iter()
        .map(|change| {
            let text = !summary.binary.contains(&change.path);

            text.then(|| whole_file(change, from, to)).flatten()
        })
        .collect();
    let specs: Vec<Vec<u8>> = asked.iter().flatten().cloned().collect();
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
                path_hex: change.path_hex.clone(),
                old_path_hex: change.from_hex.clone(),
                status: status_of(change.kind),
                additions: (!binary).then(|| lines(change.added)),
                deletions: (!binary).then(|| lines(change.deleted)),
                binary,
                too_large: size.is_some_and(|bytes| bytes > DIFF_FILE_PATCH_CAP_BYTES),
            }
        })
        .collect())
}
