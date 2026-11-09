use std::io::{BufWriter, Write};
use std::path::Path;

use markhor_contract::transfer_steps::MAX_PATCH_BYTES;

use crate::git::capped::{Ended, Flow, Limits, run_child};
use crate::git::command::{Tool, ToolError, spawn_command};
use crate::op_error::OpError;
use crate::transfer::patch::{STEP, on_index};

const LIMITS: Limits = Limits {
    max_bytes: MAX_PATCH_BYTES as usize,
    max_line: usize::MAX,
    timeout: STEP,
};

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

/* stops past the cap and kills git */
pub async fn diff_into(dir: &Path, index: &Path, out: &Path) -> Result<Diffed, OpError> {
    let args = [
        "diff",
        "--binary",
        "--no-renames",
        "--no-ext-diff",
        "--no-textconv",
        "HEAD",
    ];
    let child = spawn_command(Tool::Git, on_index(dir, index, &args))?;
    let file = tokio::fs::File::create(out)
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
    let ended = run_child(child, LIMITS, &mut sink).await?;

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

fn patch_file(error: &std::io::Error) -> OpError {
    OpError::Persistence(format!("patch file: {error}"))
}
