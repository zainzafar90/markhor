use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};
use zenro_contract::ids::ScriptRunId;
use zenro_contract::project_script::ScriptRunStatus;

use crate::process::stop::signal_group;
use crate::scripts::output::OutputTail;

const TERM_GRACE: Duration = Duration::from_secs(3);
const DRAIN_LIMIT: Duration = Duration::from_millis(500);

pub struct ScriptJob {
    pub run_id: ScriptRunId,
    pub command: String,
    pub cwd: PathBuf,
    pub project_root: String,
    pub timeout: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Exited(Option<i32>),
    TimedOut,
    Stopped,
    NotStarted,
}

pub fn status_of(ending: Ending) -> (ScriptRunStatus, Option<i32>) {
    match ending {
        Ending::Exited(Some(0)) => (ScriptRunStatus::Succeeded, Some(0)),
        Ending::Exited(code) => (ScriptRunStatus::Failed, code),
        Ending::TimedOut => (ScriptRunStatus::TimedOut, None),
        Ending::Stopped => (ScriptRunStatus::Stopped, None),
        Ending::NotStarted => (ScriptRunStatus::Failed, None),
    }
}

/* the user's own command; its group is ours */
pub fn spawn_script(job: &ScriptJob) -> Result<Child, String> {
    if !job.cwd.is_dir() {
        return Err(format!(
            "the chat folder {} does not exist",
            job.cwd.display()
        ));
    }

    let mut command = Command::new("/bin/sh");
    let worktree = job.cwd.to_string_lossy();

    command
        .arg("-c")
        .arg(format!("exec 2>&1\n{}", job.command))
        .current_dir(&job.cwd)
        .env("ZENRO_PROJECT_ROOT", &job.project_root)
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true);

    if worktree != job.project_root {
        command.env("ZENRO_WORKTREE_PATH", worktree.as_ref());
    }

    command
        .spawn()
        .map_err(|error| format!("cannot start /bin/sh: {error}"))
}

/* what is left in the pipe, briefly */
pub async fn drain(stdout: &mut ChildStdout, tail: &mut OutputTail) {
    let mut buffer = vec![0; 8192];
    let deadline = tokio::time::sleep(DRAIN_LIMIT);

    tokio::pin!(deadline);

    loop {
        tokio::select! {
            read = stdout.read(&mut buffer) => match read {
                Ok(0) | Err(_) => return,
                Ok(count) => tail.push(&buffer[..count]),
            },
            () = &mut deadline => return,
        }
    }
}

/* TERM, a grace, then KILL the group */
pub async fn terminate(child: &mut Child, group: Option<u32>) -> Option<i32> {
    let pgid = group
        .and_then(|id| libc::pid_t::try_from(id).ok())
        .filter(|id| *id > 1);

    if let Some(pgid) = pgid {
        let _ = signal_group(pgid, libc::SIGTERM);
    }

    let status = match tokio::time::timeout(TERM_GRACE, child.wait()).await {
        Ok(status) => status.ok(),
        Err(_) => {
            if let Some(pgid) = pgid {
                let _ = signal_group(pgid, libc::SIGKILL);
            }

            child.wait().await.ok()
        }
    };

    status.and_then(|status| status.code())
}

/* background children die with their script */
pub fn end_group(group: Option<u32>) {
    let pgid = group
        .and_then(|id| libc::pid_t::try_from(id).ok())
        .filter(|id| *id > 1);

    if let Some(pgid) = pgid {
        let _ = signal_group(pgid, libc::SIGTERM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_zero_exit_succeeds_and_endings_keep_their_reason() {
        assert_eq!(
            status_of(Ending::Exited(Some(0))),
            (ScriptRunStatus::Succeeded, Some(0))
        );
        assert_eq!(
            status_of(Ending::Exited(Some(3))),
            (ScriptRunStatus::Failed, Some(3))
        );
        assert_eq!(
            status_of(Ending::Exited(None)),
            (ScriptRunStatus::Failed, None)
        );
        assert_eq!(status_of(Ending::TimedOut).0, ScriptRunStatus::TimedOut);
        assert_eq!(status_of(Ending::Stopped).0, ScriptRunStatus::Stopped);
        assert_eq!(status_of(Ending::NotStarted).0, ScriptRunStatus::Failed);
    }
}
