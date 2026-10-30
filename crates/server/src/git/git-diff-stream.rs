use std::path::Path;

use markhor_contract::git::{DIFF_FILE_PATCH_CAP_BYTES, DIFF_TOTAL_PATCH_CAP_BYTES};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Child;

use crate::git::command::{READ_STEP, Tool, ToolError, kill_group, spawn};
use crate::git::diff_header::header_path;
use crate::git::diff_line::read_capped;
use crate::git::diff_section::{Accumulator, add};

pub use crate::git::diff_section::Section;

/* the parser reads a/ and b/; user settings must not change them */
pub const PREFIXES: [&str; 2] = ["--src-prefix=a/", "--dst-prefix=b/"];

pub const EXCLUDE_WORKTREES: &str = ":(exclude).markhor-worktrees";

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
        PREFIXES[0],
        PREFIXES[1],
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

/* past the patch cap a line's rest is only counted */
const LINE_KEEP: usize = DIFF_FILE_PATCH_CAP_BYTES as usize + 1;

/* text past the shared budget is dropped now, not after every file is held */
fn within_total(mut section: Section, kept: &mut u64) -> Section {
    let size = section.text.as_ref().map_or(0, |text| text.len() as u64);

    if *kept + size > DIFF_TOTAL_PATCH_CAP_BYTES {
        section.text = None;
    } else {
        *kept += size;
    }

    section
}

/* complete is false when it stopped at max_files */
async fn read_sections<R: AsyncBufReadExt + Unpin>(
    mut reader: R,
    max_files: usize,
) -> std::io::Result<(Vec<Section>, bool)> {
    let mut sections = Vec::new();
    let mut current: Option<Accumulator> = None;
    let mut line = Vec::new();

    let mut kept = 0_u64;

    while let Some(extra) = read_capped(&mut reader, &mut line, LINE_KEEP).await? {
        if let Some(rest) = line.strip_prefix(b"diff --git ") {
            if let Some(done) = current.take() {
                add(&mut sections, within_total(done.finish()?, &mut kept));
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
            accumulator.skipped(extra);
        }
    }

    if let Some(done) = current {
        add(&mut sections, within_total(done.finish()?, &mut kept));
    }

    Ok((sections, true))
}

#[cfg(test)]
#[path = "git-diff-stream-tests.rs"]
mod tests;
