use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use markhor_contract::ids::ScriptRunId;
use markhor_contract::project_script::ScriptRunStatus;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};

use crate::process::stop::end_group;
use crate::scripts::output::OutputTail;
use markhor_contract::agent_mcp::ORIGIN_VAR;

const TERM_GRACE: Duration = Duration::from_secs(3);
const DRAIN_LIMIT: Duration = Duration::from_millis(500);

#[derive(Clone)]
pub struct ScriptJob {
    pub run_id: ScriptRunId,
    pub origin: String,
    pub command: String,
    pub cwd: PathBuf,
    pub project_root: String,
    pub timeout: Duration,
    pub env: markhor_contract::project_env::ProjectEnv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Exited(Option<i32>),
    TimedOut,
    Stopped,
    NotStarted,
    CleanupUnknown,
}

pub fn status_of(ending: Ending) -> (ScriptRunStatus, Option<i32>) {
    match ending {
        Ending::Exited(Some(0)) => (ScriptRunStatus::Succeeded, Some(0)),
        Ending::Exited(code) => (ScriptRunStatus::Failed, code),
        Ending::TimedOut => (ScriptRunStatus::TimedOut, None),
        Ending::Stopped => (ScriptRunStatus::Stopped, None),
        Ending::NotStarted => (ScriptRunStatus::Failed, None),
        Ending::CleanupUnknown => (ScriptRunStatus::Unknown, None),
    }
}

/* stdin ownership supervises descendants across parent death */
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
        .arg(include_str!("script-supervisor.sh"))
        .arg("markhor-script")
        .arg(&job.command)
        .arg(TERM_GRACE.as_secs().to_string())
        .current_dir(&job.cwd)
        .env("MARKHOR_PROJECT_ROOT", &job.project_root)
        .env(ORIGIN_VAR, &job.origin)
        .env("NO_COLOR", "1")
        .envs(job.env.pairs())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true);

    if worktree != job.project_root {
        command.env("MARKHOR_WORKTREE_PATH", worktree.as_ref());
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
pub async fn terminate(child: &mut Child, group: Option<u32>) -> Result<Option<i32>, String> {
    end_group(group).await?;
    let status = tokio::time::timeout(DRAIN_LIMIT, child.wait())
        .await
        .map_err(|_| "script leader could not be reaped".to_owned())?
        .map_err(|error| format!("script wait failed: {error}"))?;

    Ok(status.code())
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::process::stop::group_alive;

    #[tokio::test]
    async fn a_script_that_exits_alone_ends_its_group_without_waiting_out_the_grace() {
        let dir = tempfile::tempdir().unwrap();
        let job = ScriptJob {
            run_id: ScriptRunId::new_v7(),
            origin: "chat-1".to_owned(),
            command: "echo done".to_owned(),
            cwd: dir.path().to_path_buf(),
            project_root: dir.path().to_string_lossy().into_owned(),
            timeout: Duration::from_secs(10),
            env: Default::default(),
        };
        let mut child = spawn_script(&job).unwrap();
        let group = child.id();
        let _ownership = child.stdin.take();

        child.wait().await.unwrap();

        let started = Instant::now();

        end_group(group).await.unwrap();

        assert!(started.elapsed() < TERM_GRACE / 3);
        assert!(!group_alive(group.unwrap().try_into().unwrap()).unwrap());
    }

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
