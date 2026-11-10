use std::os::unix::process::CommandExt;
use std::process::{Child, Command};

use crate::process::leftovers::stop_leftover_processes;
use crate::process::marker::read_start_marker;
use crate::process::owned::{Owner, owned_processes, record_owned};
use crate::store::handle::Store;

/* a shell-like group that ignores TERM and HUP */
fn stubborn_group() -> (Child, u32) {
    let child = Command::new("sh")
        .args(["-c", "trap '' TERM HUP; while :; do sleep 1; done"])
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = child.id();

    std::thread::sleep(std::time::Duration::from_millis(150));

    (child, pid)
}

async fn store() -> (Store, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();

    (store, dir)
}

#[tokio::test]
async fn the_boot_sweep_ends_a_recorded_shell_a_crash_left_and_forgets_its_row() {
    let (store, _dir) = store().await;
    let (mut child, pid) = stubborn_group();
    let marker = read_start_marker(pid).unwrap().unwrap();

    store
        .write(move |tx| record_owned(tx, pid, &marker, &Owner::Terminal))
        .await
        .unwrap();

    let stopped = stop_leftover_processes(&store).await.unwrap();
    let status = child.wait().unwrap();

    assert_eq!(stopped, 1);
    assert!(!status.success(), "the stubborn shell was not killed");
    assert!(
        store
            .read(|conn| owned_processes(conn))
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn a_recorded_group_now_owned_by_another_process_is_left_running() {
    let (store, _dir) = store().await;
    let (mut child, pid) = stubborn_group();

    store
        .write(move |tx| record_owned(tx, pid, "an older start time", &Owner::Terminal))
        .await
        .unwrap();

    stop_leftover_processes(&store).await.unwrap();

    let still_running = child.try_wait().unwrap().is_none();

    child.kill().unwrap();
    child.wait().unwrap();
    assert!(
        still_running,
        "a process that only reuses the id was killed"
    );
}
