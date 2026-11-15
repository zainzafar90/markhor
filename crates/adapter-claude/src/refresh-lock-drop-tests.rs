use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::Duration;

use tokio::time::sleep;

use super::super::LOCK_NAME;
use crate::agent_process::Agent;
use crate::group::ProcessGroup;
use crate::group_exit::leader_exited;
use crate::held_child::HeldChild;
use crate::refresh_lock::RefreshLock;

#[tokio::test]
async fn dropping_a_group_waits_for_the_refresh_lock_before_killing() {
    let root = tempfile::TempDir::new().unwrap();
    let lock_dir = root.path().join(LOCK_NAME);

    std::fs::create_dir(&lock_dir).unwrap();

    let mut child = Command::new("sleep")
        .arg("30")
        .process_group(0)
        .spawn()
        .unwrap();
    let group = ProcessGroup::from_leader(child.id())
        .unwrap()
        .with_refresh(RefreshLock::in_config(Some(root.path())));

    drop(group);
    sleep(Duration::from_millis(400)).await;

    assert!(child.try_wait().unwrap().is_none(), "killed mid-refresh");

    std::fs::remove_dir(&lock_dir).unwrap();
    sleep(Duration::from_millis(600)).await;

    assert!(child.try_wait().unwrap().is_some(), "not killed after");
}

#[tokio::test]
async fn dropping_a_cold_agent_keeps_its_process_until_the_refresh_settles() {
    let root = tempfile::TempDir::new().unwrap();
    let lock_dir = root.path().join(LOCK_NAME);

    std::fs::create_dir(&lock_dir).unwrap();

    let child = tokio::process::Command::new("sleep")
        .arg("30")
        .stdin(std::process::Stdio::piped())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let pid = libc::pid_t::try_from(child.id().unwrap()).unwrap();
    let refresh = RefreshLock::in_config(Some(root.path()));
    let group = ProcessGroup::from_leader(child.id().unwrap())
        .unwrap()
        .with_refresh(refresh.clone());

    drop(Agent::Cold {
        child: Box::new(HeldChild::new(child, refresh)),
        group,
        guard: Box::default(),
    });
    sleep(Duration::from_millis(400)).await;

    assert!(!leader_exited(pid), "killed mid-refresh");

    std::fs::remove_dir(&lock_dir).unwrap();
    sleep(Duration::from_millis(900)).await;

    assert!(leader_exited(pid), "not killed after");
}

#[tokio::test]
async fn dropping_a_cold_agent_keeps_its_stdin_open_until_the_refresh_settles() {
    let root = tempfile::TempDir::new().unwrap();
    let lock_dir = root.path().join(LOCK_NAME);

    std::fs::create_dir(&lock_dir).unwrap();

    let child = tokio::process::Command::new("cat")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let pid = libc::pid_t::try_from(child.id().unwrap()).unwrap();
    let refresh = RefreshLock::in_config(Some(root.path()));
    let group = ProcessGroup::from_leader(child.id().unwrap())
        .unwrap()
        .with_refresh(refresh.clone());

    drop(Agent::Cold {
        child: Box::new(HeldChild::new(child, refresh)),
        group,
        guard: Box::default(),
    });
    sleep(Duration::from_millis(400)).await;

    assert!(!leader_exited(pid), "stdin closed mid-refresh");

    std::fs::remove_dir(&lock_dir).unwrap();
    sleep(Duration::from_millis(900)).await;

    assert!(leader_exited(pid), "not killed after");
}
