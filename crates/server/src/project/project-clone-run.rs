use std::path::Path;
use std::process::Stdio;

use markhor_contract::clone_progress::CloneProgress;
use markhor_contract::ids::ProjectId;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{Child, Command};

use crate::git::command::{CLONE_STEP, Tool, ToolError, command, kill_group, spawn_in};
use crate::git::redact::redact;
use crate::store::handle::Store;

const MAX_PHASE: usize = 32;
const KEPT_ERROR_BYTES: usize = 4096;
const MAX_LINE: usize = 64 * 1024;

pub fn parse_progress(line: &str) -> Option<(String, u8)> {
    let line = line.trim().trim_start_matches("remote:").trim_start();
    let (phase, rest) = line.split_once(':')?;
    let phase = phase.trim();
    let digits: String = rest
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();

    if phase.is_empty()
        || phase.len() > MAX_PHASE
        || !phase.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
        || !rest.trim_start()[digits.len()..].starts_with('%')
    {
        return None;
    }

    let percent: u8 = digits.parse().ok().filter(|percent| *percent <= 100)?;

    Some((phase.to_owned(), percent))
}

/* progress lines end in \r */
fn drain_lines(buffer: &mut Vec<u8>) -> Vec<String> {
    let mut lines = Vec::new();

    while let Some(end) = buffer.iter().position(|byte| matches!(byte, b'\r' | b'\n')) {
        let line: Vec<u8> = buffer.drain(..=end).collect();

        lines.push(String::from_utf8_lossy(&line[..end]).into_owned());
    }

    lines
}

fn keep_tail(kept: &mut String, line: &str) {
    kept.push_str(line);
    kept.push('\n');

    if kept.len() > KEPT_ERROR_BYTES {
        let mut cut = kept.len() - KEPT_ERROR_BYTES;

        while !kept.is_char_boundary(cut) {
            cut += 1;
        }

        kept.drain(..cut);
    }
}

async fn follow(
    mut stderr: impl AsyncRead + Unpin,
    store: &Store,
    project_id: ProjectId,
) -> Result<String, ToolError> {
    let (mut buffer, mut chunk) = (Vec::new(), [0u8; 4096]);
    let (mut kept, mut last) = (String::new(), None);

    loop {
        let read = stderr
            .read(&mut chunk)
            .await
            .map_err(|error| ToolError::Failed(format!("git clone: {error}")))?;

        if read == 0 {
            return Ok(kept);
        }

        buffer.extend_from_slice(&chunk[..read]);

        let lines = drain_lines(&mut buffer);

        /* a remote can send one endless line */
        if buffer.len() > MAX_LINE {
            buffer.clear();
        }

        for line in lines {
            match parse_progress(&line) {
                Some(seen) if last.as_ref() != Some(&seen) => {
                    store.live_outputs().clone_progress(CloneProgress {
                        project_id,
                        phase: seen.0.clone(),
                        percent: Some(seen.1),
                    });
                    last = Some(seen);
                }
                Some(_) => {}
                None => keep_tail(&mut kept, &line),
            }
        }
    }
}

pub async fn clone_with_progress(
    store: &Store,
    project_id: ProjectId,
    dir: &Path,
    args: &[&str],
) -> Result<(), ToolError> {
    run_clone(store, project_id, dir, clone_command(dir, args)).await
}

/* a user's own ssh command wins */
fn clone_command(dir: &Path, args: &[&str]) -> Command {
    let mut git = command(Tool::Git, dir, args);

    if std::env::var_os("GIT_SSH_COMMAND").is_none() && std::env::var_os("GIT_SSH").is_none() {
        git.env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes");
    }

    git
}

/* drop kills ssh and git helpers too */
struct GroupChild(Child);

impl Drop for GroupChild {
    fn drop(&mut self) {
        kill_group(self.0.id());
    }
}

async fn run_clone(
    store: &Store,
    project_id: ProjectId,
    dir: &Path,
    mut git: Command,
) -> Result<(), ToolError> {
    /* unread stdout pipe stalls git */
    git.stdout(Stdio::null());

    let mut child = GroupChild(spawn_in(Tool::Git, dir, git)?);
    let stderr = child
        .0
        .stderr
        .take()
        .ok_or_else(|| ToolError::Failed("git clone: no stderr pipe".to_owned()))?;
    let work = async {
        let kept = follow(stderr, store, project_id).await?;
        let status = child
            .0
            .wait()
            .await
            .map_err(|error| ToolError::Failed(format!("git clone: {error}")))?;

        match status.success() {
            true => Ok(()),
            false => Err(ToolError::Failed(format!(
                "git clone failed: {}",
                redact(kept.trim())
            ))),
        }
    };

    match tokio::time::timeout(CLONE_STEP, work).await {
        Ok(result) => result,
        Err(_) => Err(ToolError::Timeout("git clone".to_owned())),
    }
}

#[cfg(test)]
#[path = "project-clone-run-tests.rs"]
mod tests;
