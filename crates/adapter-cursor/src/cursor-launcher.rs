use std::io;
use std::os::fd::{AsRawFd, RawFd};
use std::path::Path;
use std::process::Stdio;

use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::agent_home::spawn_home_env;
use markhor_contract::agent_mcp::ORIGIN_VAR;
use markhor_contract::harness::Harness;
use tokio::process::Command;

use crate::group::ProcessGroup;
use crate::scope::Scope;

/* the watcher reads the owner pipe here */
const OWNER_FD: RawFd = 3;

/* seconds between its TERM and KILL */
const WATCHER_GRACE: &str = "2";

/* watches the owner pipe, then runs the agent */
const LAUNCHER: &str = include_str!("cursor-launcher.sh");

/* origin: the chat marker for previews */
pub fn cursor_command(
    binary: &Path,
    request: &TurnRequest,
    args: &[String],
    owner_fd: RawFd,
    scope: Option<&Scope>,
) -> Command {
    let mut wrapped = scope.map(Scope::wrap).unwrap_or_default().into_iter();
    let mut command = match wrapped.next() {
        Some(program) => Command::new(program),
        None => Command::new("/bin/sh"),
    };

    command.args(wrapped);

    if scope.is_some() {
        command.arg("/bin/sh");
    }

    command
        .args(["-c", LAUNCHER, "markhor-cursor", WATCHER_GRACE])
        .arg(binary)
        .args(args)
        .current_dir(&request.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);

    command.envs(request.spawn.env.pairs());

    if let Some(origin) = &request.spawn.origin {
        command.env(ORIGIN_VAR, origin);
    }

    if let Some((var, value)) = spawn_home_env(
        Harness::Cursor,
        request.spawn.config_dir.as_deref(),
        None,
        None,
    ) {
        command.env(var, value);
    }

    /* SAFETY: place_owner only calls dup2 and fcntl */
    unsafe {
        command.pre_exec(move || place_owner(owner_fd));
    }

    command
}

fn place_owner(fd: RawFd) -> io::Result<()> {
    /* SAFETY: both calls are async-signal-safe */
    let placed = unsafe {
        match fd == OWNER_FD {
            /* dup2 onto itself keeps close-on-exec */
            true => libc::fcntl(fd, libc::F_SETFD, 0),
            false => libc::dup2(fd, OWNER_FD),
        }
    };

    match placed < 0 {
        true => Err(io::Error::last_os_error()),
        false => Ok(()),
    }
}

/* own group; pipe ends it if we die */
pub fn spawn_cursor(
    binary: &Path,
    request: &TurnRequest,
    args: &[String],
) -> Result<ProcessGroup, AdapterError> {
    let (reader, owner) = std::io::pipe()
        .map_err(|error| AdapterError::Spawn(format!("owner pipe unavailable: {error}")))?;
    let scope = Scope::detect(request.run_id);
    let child = cursor_command(binary, request, args, reader.as_raw_fd(), scope.as_ref())
        .spawn()
        .map_err(|error| AdapterError::Spawn(format!("{}: {error}", binary.display())))?;

    drop(reader);

    ProcessGroup::new(child, owner)
        .map(|group| group.with_scope(scope))
        .map_err(|error| AdapterError::Spawn(format!("agent process group unavailable: {error}")))
}

#[cfg(test)]
#[path = "launcher-tests.rs"]
mod tests;
