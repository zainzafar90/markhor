use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use super::*;
use crate::group::Cleanup;
use crate::test_request::request;

fn agent_with_a_tool(dir: &Path) -> std::path::PathBuf {
    let script = dir.join("agent.sh");
    let body = format!(
        "#!/bin/sh\nsleep 60 &\necho $! > '{}'\nwait\n",
        dir.join("tool.pid").display()
    );

    std::fs::write(&script, body).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    script
}

async fn tool_pid(dir: &Path) -> i32 {
    let file = dir.join("tool.pid");
    let deadline = Instant::now() + Duration::from_secs(5);

    while Instant::now() < deadline {
        if let Ok(text) = std::fs::read_to_string(&file)
            && let Ok(pid) = text.trim().parse()
        {
            return pid;
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    panic!("the agent never started its tool");
}

async fn gone(pid: i32) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);

    while Instant::now() < deadline {
        /* SAFETY: signal 0 only checks existence */
        if unsafe { libc::kill(pid, 0) } != 0 {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn the_agent_and_its_tools_end_when_the_server_side_pipe_closes() {
    let dir = tempfile::tempdir().unwrap();
    let mut asked = request(false, None, "go");

    asked.cwd = dir.path().display().to_string();

    let mut group = spawn_cursor(&agent_with_a_tool(dir.path()), &asked, &[]).unwrap();
    let tool = tool_pid(dir.path()).await;

    /* what a killed server does to the pipe */
    drop(group.owner.take());

    assert_eq!(group.reap(Duration::from_secs(10)).await, Cleanup::Reaped);
    assert!(gone(tool).await, "the tool outlived its server");
}

#[test]
fn a_scope_runs_the_launcher_in_place_under_systemd_run() {
    use crate::scope::{Scope, ScopeManager};

    let asked = request(false, None, "go");
    let scope = Scope::new(ScopeManager::User, asked.run_id);
    let (reader, _owner) = std::io::pipe().unwrap();
    let command = cursor_command(
        Path::new("agent"),
        &asked,
        &[],
        reader.as_raw_fd(),
        Some(&scope),
    );
    let std = command.as_std();
    let args: Vec<_> = std.get_args().map(|arg| arg.to_string_lossy()).collect();
    let divider = args.iter().position(|arg| arg == "--").unwrap();

    assert_eq!(std.get_program(), "systemd-run");
    assert_eq!(args[divider + 1], "/bin/sh");
    assert_eq!(args[divider + 2], "-c");
}

#[test]
fn without_a_scope_the_launcher_is_the_program() {
    let (reader, _owner) = std::io::pipe().unwrap();
    let command = cursor_command(
        Path::new("agent"),
        &request(false, None, "go"),
        &[],
        reader.as_raw_fd(),
        None,
    );

    assert_eq!(command.as_std().get_program(), "/bin/sh");
}
