use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use tokio::time::timeout;

use crate::agent_cli::find::{is_executable, on_path};
use crate::tailnet::fd_gate;

const MAC_APP: &str = "/Applications/Tailscale.app/Contents/MacOS/Tailscale";

#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    NotInstalled,
    TimedOut,
    /* exit code only; stderr can hold login links */
    Failed(Option<i32>),
}

#[derive(Debug, Clone, Copy)]
pub struct Deadlines {
    pub read: Duration,
    pub change: Duration,
}

const DEADLINES: Deadlines = Deadlines {
    read: Duration::from_secs(5),
    change: Duration::from_secs(15),
};

#[derive(Debug, Clone)]
pub struct Tailscale {
    program: PathBuf,
    pub deadlines: Deadlines,
}

impl Tailscale {
    pub fn at(program: PathBuf) -> Self {
        Self {
            program,
            deadlines: DEADLINES,
        }
    }

    pub fn find(path: Option<&OsStr>) -> Option<Self> {
        on_path(Path::new("tailscale"), path)
            .or_else(|| is_executable(Path::new(MAC_APP)).then(|| PathBuf::from(MAC_APP)))
            .map(Self::at)
    }

    /* argv only, never a shell */
    pub async fn run(&self, args: &[&str], deadline: Duration) -> Result<String, CliError> {
        let child = {
            let _gate = fd_gate::spawning();

            Command::new(&self.program)
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .kill_on_drop(true)
                .spawn()
        }
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => CliError::NotInstalled,
            _ => CliError::Failed(None),
        })?;
        let output = timeout(deadline, child.wait_with_output())
            .await
            .map_err(|_| CliError::TimedOut)?
            .map_err(|_| CliError::Failed(None))?;

        match output.status.success() {
            true => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
            false => Err(CliError::Failed(output.status.code())),
        }
    }
}
