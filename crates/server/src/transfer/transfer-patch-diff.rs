use std::path::Path;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use zenro_contract::transfer_steps::MAX_PATCH_BYTES;

use crate::git::command::{ToolError, kill_group};
use crate::git::wait::wait_bounded;
use crate::op_error::OpError;
use crate::transfer::patch::{STEP, on_index};

/* stops reading past the cap and kills git, so a huge diff never lands */
pub async fn diff_into(dir: &Path, index: &Path, out: &Path) -> Result<Option<u64>, OpError> {
    let args = [
        "diff",
        "--binary",
        "--no-renames",
        "--no-ext-diff",
        "--no-textconv",
        "HEAD",
    ];
    let mut child = on_index(dir, index, &args)
        .spawn()
        .map_err(|error| OpError::Persistence(format!("cannot start git: {error}")))?;
    let group = child.id();
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| OpError::Persistence("git diff has no output pipe".to_owned()))?;
    let mut file = tokio::fs::File::create(out)
        .await
        .map_err(|error| OpError::Persistence(format!("patch file: {error}")))?;
    let mut chunk = vec![0_u8; 64 * 1024];
    let mut bytes = 0_u64;

    let copied = tokio::time::timeout(STEP, async {
        loop {
            let read = stdout
                .read(&mut chunk)
                .await
                .map_err(|error| OpError::Persistence(format!("git diff output: {error}")))?;

            if read == 0 {
                return Ok::<Option<u64>, OpError>(Some(bytes));
            }

            bytes += read as u64;

            if bytes > MAX_PATCH_BYTES {
                return Ok(None);
            }

            file.write_all(&chunk[..read])
                .await
                .map_err(|error| OpError::Persistence(format!("patch file: {error}")))?;
        }
    })
    .await;

    let outcome = match copied {
        Ok(done) => done?,
        Err(_) => {
            kill_group(group);

            return Err(ToolError::Timeout("git diff".to_owned()).into());
        }
    };

    if outcome.is_none() {
        kill_group(group);
    }

    file.flush()
        .await
        .map_err(|error| OpError::Persistence(format!("patch file: {error}")))?;

    let done = wait_bounded(child, STEP, "git diff").await?;

    if outcome.is_some() && !done.status.success() {
        return Err(ToolError::Failed(format!(
            "git diff failed: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ))
        .into());
    }

    Ok(outcome)
}
