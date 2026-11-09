#![allow(clippy::unwrap_used)]

use std::os::unix::process::CommandExt;

use super::*;

#[cfg(target_os = "linux")]
#[test]
fn an_unreaped_zombie_is_not_a_running_group() {
    let mut child = std::process::Command::new("true")
        .process_group(0)
        .spawn()
        .unwrap();
    let group = child.id() as libc::pid_t;
    let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::uninit();

    /* observe exit without reaping our child */
    let waited = unsafe {
        libc::waitid(
            libc::P_PID,
            child.id(),
            info.as_mut_ptr(),
            libc::WEXITED | libc::WNOWAIT,
        )
    };
    let alive = group_alive(group);

    child.wait().unwrap();
    assert_eq!(waited, 0);
    assert_eq!(alive, Ok(false));
}

#[test]
fn signalling_a_group_whose_leader_already_exited_is_not_an_error() {
    let mut child = std::process::Command::new("true")
        .process_group(0)
        .spawn()
        .unwrap();
    let group = child.id() as libc::pid_t;

    std::thread::sleep(Duration::from_millis(300));

    let sent = signal_group(group, libc::SIGTERM);

    child.wait().unwrap();
    assert!(sent.is_ok(), "{sent:?}");
}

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

#[test]
fn a_child_that_outlives_its_leader_after_term_is_still_ended() {
    /* leader quits on TERM; its descendants ignore it */
    let mut leader_process = std::process::Command::new("sh")
        .args([
            "-c",
            "(trap '' TERM; while :; do sleep 1; done) & trap 'exit 0' TERM; wait",
        ])
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = leader_process.id();

    std::thread::sleep(Duration::from_millis(150));

    let marker = read_start_marker(pid).unwrap().unwrap();
    let reaper = std::thread::spawn(move || leader_process.wait());
    let stopped = stop_owned(pid as libc::pid_t, Duration::from_millis(300), || {
        leader(pid, &marker)
    });
    let survivors = group_alive(pid as libc::pid_t);

    reaper.join().unwrap().unwrap();

    if survivors == Ok(true) {
        /* SAFETY: our own test group */
        unsafe { libc::killpg(pid as libc::pid_t, libc::SIGKILL) };
    }

    assert_eq!(survivors, Ok(false), "a child was abandoned");
    assert_eq!(stopped, Ok(Leftover::Killed));
}
