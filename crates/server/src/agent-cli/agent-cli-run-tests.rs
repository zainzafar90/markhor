use std::path::Path;
use std::time::{Duration, Instant};

use super::{Ended, run_capped};
use crate::process::stop::group_alive;

const SH: &str = "/bin/sh";

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_probe_waits_for_an_updaters_executable_writer() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("agent");

    std::fs::write(&binary, "#!/bin/sh\necho 1.2.3\n").unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();

    let writer = std::fs::OpenOptions::new()
        .write(true)
        .open(&binary)
        .unwrap();
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        drop(writer);
    });
    let mut text = String::new();
    let found = super::run_streaming(
        &binary,
        &["--version"],
        &[],
        Duration::from_secs(2),
        true,
        async |_| Ok(()),
        |_, bytes| text.push_str(&String::from_utf8_lossy(bytes)),
    )
    .await;

    release.join().unwrap();

    assert_eq!(found.unwrap(), Ended::Exited(Some(0)));
    assert_eq!(text, "1.2.3\n");
}

#[tokio::test]
async fn stdout_and_stderr_are_both_captured_with_the_exit_code() {
    let script = "echo out; echo err >&2; exit 3";
    let got = run_capped(
        Path::new(SH),
        &["-c", script],
        &[],
        Duration::from_secs(5),
        4096,
    )
    .await
    .unwrap();

    assert_eq!(got.ended, Ended::Exited(Some(3)));
    assert!(
        got.text.contains("out") && got.text.contains("err"),
        "{}",
        got.text
    );
}

#[tokio::test]
async fn output_past_the_cap_is_dropped_without_blocking_the_command() {
    let script = "yes x | head -c 1000000";
    let got = run_capped(
        Path::new(SH),
        &["-c", script],
        &[],
        Duration::from_secs(5),
        100,
    )
    .await
    .unwrap();

    assert_eq!(got.ended, Ended::Exited(Some(0)));
    assert_eq!(got.text.len(), 100);
}

#[tokio::test]
async fn a_command_past_its_limit_times_out_and_its_whole_group_dies() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("leader.pid");
    let script = format!("echo $$ > {}; sleep 60 & sleep 60", pid_file.display());
    let started = Instant::now();
    let got = run_capped(
        Path::new(SH),
        &["-c", &script],
        &[],
        Duration::from_millis(300),
        4096,
    )
    .await
    .unwrap();
    let leader: libc::pid_t = std::fs::read_to_string(&pid_file)
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    assert_eq!(got.ended, Ended::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(8));
    assert!(
        !group_alive(leader).unwrap(),
        "a member outlived the timeout"
    );
}

#[tokio::test]
async fn a_background_child_holding_the_pipe_does_not_hold_the_command_up() {
    let got = run_capped(
        Path::new(SH),
        &["-c", "sleep 60 & echo done"],
        &[],
        Duration::from_secs(30),
        4096,
    )
    .await
    .unwrap();

    assert_eq!(got.ended, Ended::Exited(Some(0)));
    assert!(got.text.contains("done"));
}

#[tokio::test]
async fn a_missing_binary_is_an_error_not_an_empty_result() {
    let error = run_capped(
        Path::new("/no/such/cli"),
        &[],
        &[],
        Duration::from_secs(1),
        10,
    )
    .await
    .err()
    .unwrap();

    assert!(error.contains("/no/such/cli"), "{error}");
}
