use std::path::Path;
use std::process::Stdio;

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Child;

use crate::files::budget::{MAX_BYTES, MAX_ENTRIES, SCAN_LIMIT};
use crate::files::list::{Listing, git_listing};
use crate::files::write_fd::Dir;
use crate::git::command::{Tool, ToolError, kill_group};
use crate::git::ls_files::LS_FILES;

struct GitScan(Child);

impl Drop for GitScan {
    fn drop(&mut self) {
        kill_group(self.0.id());
    }
}

pub async fn git_files_at(dir: &Dir) -> Result<Option<Listing>, ToolError> {
    /* fchdir replaces this; no path reopen */
    let mut command = crate::git::command::command(Tool::Git, Path::new("/"), LS_FILES);

    command.stderr(Stdio::null());
    dir.bind_command(&mut command)
        .map_err(|error| ToolError::Failed(error.to_string()))?;

    let child = command.spawn().map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            return ToolError::Missing(Tool::Git);
        }

        ToolError::Failed(error.to_string())
    })?;
    let mut scan = GitScan(child);

    scan_output(&mut scan).await
}

async fn scan_output(scan: &mut GitScan) -> Result<Option<Listing>, ToolError> {
    let stdout = scan
        .0
        .stdout
        .take()
        .ok_or_else(|| ToolError::Failed("git output pipe missing".to_owned()))?;
    let result = tokio::time::timeout(SCAN_LIMIT, async {
        let (output, truncated) = bounded_output(stdout).await?;

        if truncated {
            kill_group(scan.0.id());
        }

        let status = scan.0.wait().await?;

        if !truncated && !status.success() {
            return Ok(None);
        }

        let mut listing = git_listing(&String::from_utf8_lossy(&output));

        listing.truncated |= truncated;

        Ok::<_, std::io::Error>(Some(listing))
    })
    .await;

    match result {
        Ok(result) => result.map_err(|error| ToolError::Failed(error.to_string())),
        Err(_) => {
            kill_group(scan.0.id());
            let _ = scan.0.wait().await;

            Err(ToolError::Timeout("git ls-files".to_owned()))
        }
    }
}

async fn bounded_output(mut stdout: impl AsyncRead + Unpin) -> std::io::Result<(Vec<u8>, bool)> {
    let mut output = Vec::new();
    let mut entries = 0;
    let mut buffer = [0; 8192];

    loop {
        let count = stdout.read(&mut buffer).await?;

        if count == 0 {
            return Ok((output, false));
        }

        let mut rest = &buffer[..count];

        while !rest.is_empty() {
            if output.len() == MAX_BYTES || entries == MAX_ENTRIES {
                output.truncate(
                    output
                        .iter()
                        .rposition(|byte| *byte == 0)
                        .map_or(0, |at| at + 1),
                );

                return Ok((output, true));
            }

            let room = (MAX_BYTES - output.len()).min(rest.len());
            let (take, nuls) = within_budget(&rest[..room], MAX_ENTRIES - entries);

            output.extend_from_slice(&rest[..take]);
            entries += nuls;
            rest = &rest[take..];
        }
    }
}

fn within_budget(window: &[u8], nul_budget: usize) -> (usize, usize) {
    let nuls = window.iter().filter(|byte| **byte == 0).count();

    if nuls <= nul_budget {
        return (window.len(), nuls);
    }

    let last = window
        .iter()
        .enumerate()
        .filter(|(_, byte)| **byte == 0)
        .nth(nul_budget - 1)
        .map_or(window.len(), |(at, _)| at + 1);

    (last, nul_budget)
}

#[cfg(test)]
#[path = "folder-files-git-tests.rs"]
mod tests;
