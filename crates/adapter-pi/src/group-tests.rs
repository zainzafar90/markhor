use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use super::{Cleanup, ProcessGroup};
use crate::adapter::Timeouts;

#[test]
fn zombie_permission_noise_is_debug_but_live_signal_failures_still_warn() {
    let permission = std::io::Error::from_raw_os_error(libc::EPERM);

    assert!(super::signal_warning(&permission, false));
    assert!(!super::signal_warning(&permission, true));
    assert!(super::signal_warning(
        &std::io::Error::from_raw_os_error(libc::EIO),
        true
    ));
    assert!(!super::signal_warning(
        &std::io::Error::from_raw_os_error(libc::ESRCH),
        false
    ));
}

fn alive(pid: i32) -> bool {
    /* SAFETY: signal 0 only checks existence */
    unsafe { libc::kill(pid, 0) == 0 }
}

fn fast() -> Timeouts {
    Timeouts {
        handshake: Duration::from_secs(5),
        silence: Duration::from_secs(5),
        interrupt_grace: Duration::from_millis(300),
        kill_grace: Duration::from_millis(300),
        ..Timeouts::default()
    }
}

/* leader exits, a member stays in its group */
async fn orphaned_member() -> (ProcessGroup, i32) {
    let leader = Command::new("sh")
        .args(["-c", "sleep 30 & echo $!"])
        .process_group(0)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut group = ProcessGroup::new(leader).unwrap();
    let (_, stdout, _) = group.pipes();
    let mut line = String::new();

    BufReader::new(stdout.unwrap())
        .read_line(&mut line)
        .await
        .unwrap();

    (group, line.trim().parse().unwrap())
}

async fn survives(member: i32) -> bool {
    tokio::time::sleep(Duration::from_millis(200)).await;

    let survived = alive(member);

    /* SAFETY: the member this test started */
    unsafe { libc::kill(member, libc::SIGKILL) };

    survived
}

#[tokio::test]
async fn an_exited_unreaped_leader_still_pins_and_kills_its_group() {
    let (group, member) = orphaned_member().await;

    group.leader_exit().await.unwrap();
    group.kill();

    assert!(
        !survives(member).await,
        "the zombie-pinned group was not killed"
    );
}

#[tokio::test]
async fn a_reaped_leaders_group_id_is_never_signalled() {
    let (mut group, member) = orphaned_member().await;

    group.leader_exit().await.unwrap();

    assert_eq!(group.reap(Duration::from_secs(5)).await, Cleanup::Reaped);

    group.terminate();
    group.kill();
    drop(group);

    assert!(
        survives(member).await,
        "a reaped leader's group id was signalled"
    );
}

#[tokio::test]
async fn dropping_the_owner_kills_the_group_before_the_leader_is_reaped() {
    let (group, member) = orphaned_member().await;

    group.leader_exit().await.unwrap();
    drop(group);

    assert!(
        !survives(member).await,
        "drop reaped before killing the group"
    );
}

#[tokio::test]
async fn a_failed_exit_watch_is_an_error_and_never_signals_the_group() {
    let (mut group, member) = orphaned_member().await;
    let leader = group.leader() as i32;

    /* SAFETY: our own child, reaped behind tokio */
    unsafe { libc::waitpid(leader, std::ptr::null_mut(), 0) };

    assert!(group.leader_exit().await.is_err(), "an error read as exit");

    let cleanup = tokio::time::timeout(Duration::from_secs(5), group.stop(&fast())).await;

    assert!(matches!(cleanup, Ok(Cleanup::Unknown(_))), "{cleanup:?}");

    group.kill();
    drop(group);

    assert!(
        survives(member).await,
        "signalled after ownership became unknown"
    );
}
