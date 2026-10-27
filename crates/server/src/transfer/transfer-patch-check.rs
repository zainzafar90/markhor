use std::path::Path;

use zenro_contract::reply::ErrorCode;
use zenro_contract::transfer_steps::MAX_PATCH_FILES;

use crate::git::command::{PUBLISH_STEP, Tool, run};
use crate::op_error::OpError;
use crate::project::paths::path_text;

/* binary hunks deflate: their expanded size is bounded apart from the file */
const MAX_EXPANDED_BYTES: u64 = 200 * 1024 * 1024;
const KIND_MASK: u32 = 0o170_000;
const SYMLINK: u32 = 0o120_000;
const GITLINK: u32 = 0o160_000;

fn refused(why: &str) -> OpError {
    OpError::rejected(ErrorCode::MoveRefused, why)
}

/* a mode git would write; links and submodules never arrive in a patch */
fn plain_mode(text: &[u8]) -> bool {
    let parsed = std::str::from_utf8(text)
        .ok()
        .and_then(|text| u32::from_str_radix(text.trim_end_matches('\r'), 8).ok());

    parsed.is_some_and(|mode| !matches!(mode & KIND_MASK, SYMLINK | GITLINK))
}

fn literal_size(line: &[u8]) -> Option<u64> {
    let digits = line.strip_prefix(b"literal ")?;

    std::str::from_utf8(digits).ok()?.trim_end().parse().ok()
}

/* every line, so a header git reads cannot hide; extra matches only refuse */
pub fn scan_patch(patch: &[u8]) -> Result<(), OpError> {
    let mut expanded = 0_u64;

    for line in patch.split(|byte| *byte == b'\n') {
        let mode = line
            .strip_prefix(b"new file mode ")
            .or_else(|| line.strip_prefix(b"new mode "))
            .or_else(|| {
                let rest = line.strip_prefix(b"index ")?;
                let mut words = rest.split(|byte| *byte == b' ');

                words.nth(1)
            });

        if mode.is_some_and(|mode| !plain_mode(mode)) {
            return Err(refused(
                "The uncommitted changes add a link or submodule, which a move does not carry",
            ));
        }

        /* a delta's result size hides inside its deflated stream */
        if line.starts_with(b"delta ") {
            return Err(refused(
                "A changed binary file travels as a delta there; commit it first",
            ));
        }

        expanded = expanded.saturating_add(literal_size(line).unwrap_or(0));
    }

    match expanded > MAX_EXPANDED_BYTES {
        true => Err(refused("The uncommitted binary changes are too large")),
        false => Ok(()),
    }
}

/* git's own count of the files it would touch */
async fn count_files(worktree: &Path, patch: &str) -> Result<u64, OpError> {
    let done = run(
        Tool::Git,
        worktree,
        &["apply", "--numstat", "-z", patch],
        PUBLISH_STEP,
    )
    .await?;

    if !done.success {
        return Err(refused(&format!(
            "The uncommitted changes are not a valid patch: {}",
            done.stderr
        )));
    }

    Ok(done
        .stdout
        .split('\0')
        .filter(|entry| entry.splitn(3, '\t').count() == 3)
        .count() as u64)
}

/* nothing runs and nothing is written until the patch passes */
pub async fn check_patch(worktree: &Path, patch: &Path) -> Result<(), OpError> {
    let bytes = tokio::fs::read(patch)
        .await
        .map_err(|error| OpError::Persistence(format!("staged patch: {error}")))?;

    scan_patch(&bytes)?;

    if count_files(worktree, &path_text(patch)?).await? > MAX_PATCH_FILES {
        return Err(refused("The uncommitted changes touch too many files"));
    }

    Ok(())
}

#[cfg(test)]
#[path = "transfer-patch-check-tests.rs"]
mod tests;
