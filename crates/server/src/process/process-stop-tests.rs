#![allow(clippy::unwrap_used)]

use std::os::unix::process::CommandExt;

use super::*;

/* a group that ignores SIGTERM */
fn stubborn_group() -> (std::process::Child, u32, String) {
    let child = std::process::Command::new("sh")
        .args(["-c", "trap '' TERM; while :; do sleep 1; done"])
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = child.id();

    std::thread::sleep(Duration::from_millis(100));

    let marker = read_start_marker(pid).unwrap().unwrap();

    (child, pid, marker)
}

#[test]
fn a_group_replaced_during_the_grace_is_never_killed() {
    let (mut child, pid, marker) = stubborn_group();
    let mut checks = 0;

    let stopped = stop_owned(pid as libc::pid_t, Duration::from_millis(300), || {
        checks += 1;

        match checks {
            1 => leader(pid, &marker),
            _ => leader(pid, "a replacement's start time"),
        }
    });
    let survived = child.try_wait().unwrap().is_none();

    child.kill().unwrap();
    child.wait().unwrap();

    assert_eq!(stopped, Ok(Leftover::Terminated));
    assert!(survived, "a replacement group got SIGKILL");
}

#[test]
fn a_group_whose_leader_is_gone_is_left_alone_as_unverified() {
    let mut leader = std::process::Command::new("sh")
        .args(["-c", "sleep 30 & exit 0"])
        .process_group(0)
        .spawn()
        .unwrap();
    let pgid = leader.id() as libc::pid_t;

    leader.wait().unwrap();

    let stopped = stop_owned(pgid, Duration::from_millis(100), || Ok(Leader::Gone));
    let member_alive = group_alive(pgid);

    /* SAFETY: our own test group */
    unsafe { libc::killpg(pgid, libc::SIGKILL) };

    assert_eq!(stopped, Ok(Leftover::Orphaned));
    assert_eq!(member_alive, Ok(true), "an unverified group was signalled");
}

#[test]
fn a_stubborn_group_still_ours_is_killed_after_the_grace() {
    let (mut child, pid, marker) = stubborn_group();

    let stopped = stop_owned(pid as libc::pid_t, Duration::from_millis(300), || {
        leader(pid, &marker)
    });

    child.wait().unwrap();

    assert_eq!(stopped, Ok(Leftover::Killed));
}
