use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::Duration;

use tokio::time::sleep;

use super::super::LOCK_NAME;
use crate::group::ProcessGroup;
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
