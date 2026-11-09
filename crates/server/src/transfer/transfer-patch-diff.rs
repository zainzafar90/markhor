use std::io::{BufWriter, Write};
use std::path::Path;

use tokio::io::AsyncWriteExt;

use markhor_contract::transfer_steps::MAX_PATCH_BYTES;

use crate::git::capped::{Ended, Flow, Limits, run_child};
use crate::git::command::{Tool, ToolError, command, spawn_command};
use crate::op_error::OpError;
use crate::transfer::patch::{STEP, on_index, output, track_untracked};
use crate::transfer::patch_sections::UNSTAGED_MARK;

pub enum Diffed {
    Bytes(u64),
    TooBig,
    LfsPointers,
}

/* a pointer line, added or kept as context */
fn is_pointer_line(line: &[u8]) -> bool {
    matches!(line.first(), Some(b'+' | b' '))
        && line[1..].starts_with(b"version https://git-lfs.github.com/spec/v1")
}

/* appends after `used` bytes in `out` */
pub struct Diff<'a> {
    pub dir: &'a Path,
    pub index: Option<&'a Path>,
    pub args: &'a [&'a str],
    pub out: &'a Path,
    pub used: u64,
}

/* stops past the cap and kills git */
pub async fn diff_into(diff: Diff<'_>) -> Result<Diffed, OpError> {
    let git = match diff.index {
        Some(index) => on_index(diff.dir, index, diff.args),
        None => command(Tool::Git, diff.dir, diff.args),
    };
    let limits = Limits {
        max_bytes: MAX_PATCH_BYTES.saturating_sub(diff.used) as usize,
        max_line: usize::MAX,
        timeout: STEP,
    };
    let child = spawn_command(Tool::Git, git)?;
    let file = tokio::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(diff.used > 0)
        .truncate(diff.used == 0)
        .open(diff.out)
        .await
        .map_err(|error| patch_file(&error))?
        .into_std()
        .await;
    let mut writer = BufWriter::new(file);
    let mut written = Ok(());
    let mut bytes = 0_u64;
    let mut pointers = false;
    let mut sink = |line: &[u8]| {
        bytes += line.len() as u64 + 1;
        pointers |= is_pointer_line(line);

        /* lines arrive newline-split; git ends each with one */
        written = writer
            .write_all(line)
            .and_then(|()| writer.write_all(b"\n"));

        match written {
            Ok(()) => Flow::Continue,
            Err(_) => Flow::Stop,
        }
    };
    let ended = run_child(child, limits, &mut sink).await?;

    written.map_err(|error| patch_file(&error))?;
    writer.flush().map_err(|error| patch_file(&error))?;

    match ended {
        Ended::Exited { success: true, .. } if pointers => Ok(Diffed::LfsPointers),
        Ended::Exited { success: true, .. } => Ok(Diffed::Bytes(bytes)),
        Ended::Exited { stderr, .. } => {
            Err(ToolError::Failed(format!("git diff failed: {stderr}")).into())
        }
        Ended::ByteCap => Ok(Diffed::TooBig),
        Ended::TimedOut => Err(ToolError::Timeout("git diff".to_owned()).into()),
        Ended::Stopped => Err(OpError::Persistence("patch file: write stopped".to_owned())),
    }
}

const DIFF_FLAGS: [&str; 5] = [
    "diff",
    "--binary",
    "--no-renames",
    "--no-ext-diff",
    "--no-textconv",
];

/* folder's index copied, so its own stays untouched */
pub async fn copy_index(dir: &Path, index: &Path) -> Result<(), OpError> {
    let found = output(
        command(Tool::Git, dir, &["rev-parse", "--git-path", "index"]),
        "git rev-parse",
    )
    .await?;
    let real = dir.join(String::from_utf8_lossy(&found).trim());

    match tokio::fs::copy(&real, index).await {
        Ok(_) => Ok(()),
        Err(error) => Err(OpError::Persistence(format!("patch scratch: {error}"))),
    }
}

/* staged section first, then the mark, then unstaged */
pub async fn both_sections(
    dir: &Path,
    index: &Path,
    list: &Path,
    out: &Path,
) -> Result<Diffed, OpError> {
    let mut staged_args = DIFF_FLAGS.to_vec();

    staged_args.extend(["--cached", "HEAD"]);

    let staged = diff_into(Diff {
        dir,
        index: Some(index),
        args: &staged_args,
        out,
        used: 0,
    })
    .await?;
    let Diffed::Bytes(mut used) = staged else {
        return Ok(staged);
    };

    if track_untracked(dir, index, list).await?.is_none() {
        return Ok(Diffed::TooBig);
    }

    if used > 0 {
        let mark = UNSTAGED_MARK.as_bytes();
        let mut file = tokio::fs::OpenOptions::new()
            .append(true)
            .open(out)
            .await
            .map_err(|error| OpError::Persistence(format!("patch file: {error}")))?;

        file.write_all(mark)
            .await
            .map_err(|error| OpError::Persistence(format!("patch file: {error}")))?;
        used += mark.len() as u64;
    }

    let rest = diff_into(Diff {
        dir,
        index: Some(index),
        args: &DIFF_FLAGS,
        out,
        used,
    })
    .await?;

    Ok(match rest {
        Diffed::Bytes(more) => Diffed::Bytes(used + more),
        other => other,
    })
}

fn patch_file(error: &std::io::Error) -> OpError {
    OpError::Persistence(format!("patch file: {error}"))
}
