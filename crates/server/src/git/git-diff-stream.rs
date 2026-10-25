use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Child;

use crate::git::command::{READ_STEP, Tool, ToolError, kill_group, spawn};
use crate::git::diff_header::header_path;
use crate::git::diff_section::{Accumulator, add};

pub use crate::git::diff_section::Section;

pub const EXCLUDE_WORKTREES: &str = ":(exclude).zenro-worktrees";

/* streams the work tree's diff; memory bounded by file cap */
pub async fn stream_patches(
    dir: &Path,
    base: &str,
    max_files: usize,
) -> Result<Vec<Section>, ToolError> {
    let args = [
        "diff",
        "-M",
        "--no-color",
        "--no-ext-diff",
        base,
        "--",
        ".",
        EXCLUDE_WORKTREES,
    ];

    collect_patches(spawn(Tool::Git, dir, &args)?, max_files).await
}

/* reads a spawned diff; stops it once max_files are in */
pub async fn collect_patches(
    mut child: Child,
    max_files: usize,
) -> Result<Vec<Section>, ToolError> {
    let group = child.id();
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| ToolError::Failed("git diff has no stdout".to_owned()))?;
    let reading = read_sections(BufReader::new(stdout), max_files);
    let (sections, complete) = match tokio::time::timeout(READ_STEP, reading).await {
        Err(_) => {
            kill_group(group);

            return Err(ToolError::Timeout("git diff".to_owned()));
        }
        Ok(result) => result.map_err(|error| ToolError::Failed(format!("git diff: {error}")))?,
    };

    if !complete {
        kill_group(group);

        return Ok(sections);
    }

    let mut stderr = String::new();

    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr).await;
    }

    let status = tokio::time::timeout(READ_STEP, child.wait())
        .await
        .map_err(|_| ToolError::Timeout("git diff".to_owned()))?
        .map_err(|error| ToolError::Failed(format!("git diff: {error}")))?;

    if !status.success() {
        return Err(ToolError::Failed(format!(
            "git diff failed: {}",
            stderr.trim()
        )));
    }

    Ok(sections)
}

/* complete is false when it stopped at max_files */
async fn read_sections<R: AsyncBufReadExt + Unpin>(
    mut reader: R,
    max_files: usize,
) -> std::io::Result<(Vec<Section>, bool)> {
    let mut sections = Vec::new();
    let mut current: Option<Accumulator> = None;
    let mut line = Vec::new();

    loop {
        line.clear();

        if reader.read_until(b'\n', &mut line).await? == 0 {
            break;
        }

        if let Some(rest) = line.strip_prefix(b"diff --git ") {
            if let Some(done) = current.take() {
                add(&mut sections, done.finish()?);
            }

            let next = Accumulator::new(rest);
            let same_file = sections.last().map(|last| last.path.as_str())
                == header_path(&next.header, None).as_deref();

            if sections.len() == max_files && !same_file {
                return Ok((sections, false));
            }

            current = Some(next);
        } else if let Some(accumulator) = current.as_mut() {
            accumulator.push(&line);
        }
    }

    if let Some(done) = current {
        add(&mut sections, done.finish()?);
    }

    Ok((sections, true))
}

#[cfg(test)]
#[path = "git-diff-stream-tests.rs"]
mod tests;
