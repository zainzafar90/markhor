use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

use super::ProcessGroup;

fn alive(pid: i32) -> bool {
    /* SAFETY: signal 0 only checks existence */
    unsafe { libc::kill(pid, 0) == 0 }
}

/* leader exits, a member stays in its group */
async fn orphaned_member() -> (Child, ProcessGroup, i32) {
    let mut leader = Command::new("sh")
        .args(["-c", "sleep 30 & echo $!"])
        .process_group(0)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let group = ProcessGroup::from_leader(leader.id().unwrap()).unwrap();
    let stdout = leader.stdout.take().unwrap();
    let mut line = String::new();

    BufReader::new(stdout).read_line(&mut line).await.unwrap();

    (leader, group, line.trim().parse().unwrap())
}

#[tokio::test]
async fn an_exited_unreaped_leader_still_pins_and_kills_its_group() {
    let (mut leader, group, member) = orphaned_member().await;

    group.leader_exit().await;
    group.kill();
    tokio::time::sleep(Duration::from_millis(200)).await;

    let survived = alive(member);

    leader.wait().await.unwrap();
    group.leader_reaped();
    group.release();

    assert!(!survived, "the zombie-pinned group was not killed");
}

#[tokio::test]
async fn a_reaped_leaders_group_id_is_never_signalled() {
    let (mut leader, group, member) = orphaned_member().await;

    leader.wait().await.unwrap();
    group.leader_reaped();

    group.terminate();
    group.kill();
    drop(group);
    tokio::time::sleep(Duration::from_millis(200)).await;

    let survived = alive(member);

    /* SAFETY: the member this test started */
    unsafe { libc::kill(member, libc::SIGKILL) };

    assert!(survived, "a reaped leader's group id was signalled");
}
