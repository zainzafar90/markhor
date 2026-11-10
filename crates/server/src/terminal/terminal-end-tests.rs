use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use super::*;
use crate::terminal::pty::{Launch, Pty, open_pty};

fn shell(dir: &std::path::Path) -> (Pty, tokio::process::Child) {
    open_pty(Launch {
        shell: PathBuf::from("/bin/sh"),
        args: vec!["-l".into()],
        folder: dir.to_path_buf(),
        env: vec![(OsString::from("PATH"), OsString::from("/usr/bin:/bin"))],
        hidden: Vec::new(),
        cols: 80,
        rows: 24,
    })
    .unwrap()
}

/* pid printed by the shell after the marker */
async fn job_pid(pty: &Pty, command: &str) -> libc::pid_t {
    pty.write_all(format!("{command} & echo job=$!\n").as_bytes())
        .await
        .unwrap();

    let mut seen = String::new();
    let mut buffer = vec![0; 4096];

    for _ in 0..100 {
        let count = tokio::time::timeout(Duration::from_secs(5), pty.read(&mut buffer))
            .await
            .unwrap()
            .unwrap();

        seen.push_str(&String::from_utf8_lossy(&buffer[..count]));

        let found = seen
            .lines()
            .filter_map(|line| line.split_once("job=").map(|(_, digits)| digits.trim()))
            .find_map(|digits| digits.parse::<libc::pid_t>().ok());

        if let Some(pid) = found {
            return pid;
        }
    }

    panic!("the shell never printed its job: {seen}");
}

/* kernel waits on unread output when leader exits */
async fn end_while_draining(pty: &Pty) {
    let drain = async {
        let mut buffer = vec![0; 4096];

        while let Ok(count) = pty.read(&mut buffer).await {
            if count == 0 {
                return;
            }
        }
    };
    let (ended, ()) = tokio::join!(end_terminal(pty.group, &pty.tty, &[]), drain);

    ended.unwrap();
}

fn alive(pid: libc::pid_t) -> bool {
    crate::process::marker::read_start_marker(pid as u32)
        .unwrap()
        .is_some()
}

async fn gone_within(pid: libc::pid_t, wait: Duration) -> bool {
    let deadline = tokio::time::Instant::now() + wait;

    while tokio::time::Instant::now() < deadline {
        if !alive(pid) {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn closing_ends_a_background_job_the_shell_started() {
    let dir = tempfile::tempdir().unwrap();
    let (pty, mut child) = shell(dir.path());
    let job = job_pid(&pty, "sleep 999").await;

    end_while_draining(&pty).await;
    child.wait().await.unwrap();

    assert!(gone_within(job, Duration::from_secs(2)).await);
}

#[tokio::test]
async fn closing_ends_a_job_that_ignores_hangup() {
    let dir = tempfile::tempdir().unwrap();
    let (pty, mut child) = shell(dir.path());
    let job = job_pid(&pty, "nohup sleep 999 >/dev/null 2>&1").await;

    end_while_draining(&pty).await;
    child.wait().await.unwrap();

    assert!(gone_within(job, Duration::from_secs(2)).await);
}

#[tokio::test]
async fn closing_reaches_a_shell_that_ignores_hangup_and_term_after_the_grace() {
    let dir = tempfile::tempdir().unwrap();
    let (pty, mut child) = shell(dir.path());
    let shell_pid = pty.group as libc::pid_t;

    pty.write_all(b"trap '' HUP TERM\n").await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    end_while_draining(&pty).await;
    child.wait().await.unwrap();

    assert!(!alive(shell_pid));
}

#[tokio::test]
async fn groups_are_listed_from_the_terminal_name_only() {
    let dir = tempfile::tempdir().unwrap();
    let (pty, _child) = shell(dir.path());
    let groups = attached_groups(&pty.tty).await.unwrap();

    pty.kill_group_now();
    assert!(groups.contains(&pty.group), "{groups:?}");
    /* SAFETY: reads our own group */
    let ours = unsafe { libc::getpgrp() } as u32;

    assert!(!groups.contains(&ours));
}

#[tokio::test]
async fn a_name_that_is_not_a_terminal_is_refused_before_ps_sees_it() {
    for name in ["", "ttys001 -ax", "../etc", "-A"] {
        assert!(attached_groups(name).await.is_err(), "{name}");
    }
}

#[test]
fn only_children_of_the_shell_outside_its_group_are_jobs() {
    let helpers = b" 1 92800\n 92801 92800\n 85381 92686\n";
    let job = b" 92686 92686\n 92686 93100\n";

    assert!(!shell_job(helpers, 92686));
    assert!(shell_job(job, 92686));
    assert!(!shell_job(b"", 92686));
}
