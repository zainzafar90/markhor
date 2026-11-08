use std::time::Duration;

use markhor_contract::terminal::EndReason;

use crate::terminal::test_rig::{output_has, start, start_with, type_line};

#[tokio::test]
async fn a_shell_that_exits_ends_the_terminal_with_its_exit_code() {
    let rig = start();

    type_line(&rig.session, "c", 0, "exit 7\n").await;

    let end = rig.done.await.unwrap();

    assert_eq!(end.reason, EndReason::Exited);
    assert_eq!(end.exit_code, Some(7));
    assert_eq!(*rig.session.shared.ended.borrow(), Some(end));
}

#[tokio::test]
async fn closing_ends_the_shell_and_its_background_job() {
    let rig = start();

    type_line(
        &rig.session,
        "c",
        0,
        "sleep 999 & printf 'j%sb=%s\\n' o $!\n",
    )
    .await;

    let text = output_has(&rig.session, "job=").await;
    let job: libc::pid_t = text
        .lines()
        .filter_map(|line| line.split_once("job=").map(|(_, digits)| digits.trim()))
        .find_map(|digits| digits.parse().ok())
        .unwrap();

    rig.session.request_end(EndReason::Closed);

    let end = rig.done.await.unwrap();

    tokio::time::sleep(Duration::from_millis(200)).await;
    let alive = crate::process::marker::read_start_marker(job as u32)
        .unwrap()
        .is_some();

    assert_eq!(end.reason, EndReason::Closed);
    assert!(!alive, "the background job outlived Close");
}

#[tokio::test]
async fn a_server_stop_ends_the_shell_with_its_reason() {
    let rig = start();

    rig.shutdown.send_replace(true);

    let end = rig.done.await.unwrap();

    assert_eq!(end.reason, EndReason::ServerStopped);
}

#[tokio::test]
async fn an_unattended_terminal_is_ended_as_idle() {
    let rig = start_with(Duration::from_millis(300));
    let end = tokio::time::timeout(Duration::from_secs(10), rig.done)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(end.reason, EndReason::Idle);
}

#[tokio::test]
async fn a_watched_terminal_is_not_ended_as_idle() {
    let rig = start_with(Duration::from_millis(300));
    let watching = rig.session.shared.viewer();

    tokio::time::sleep(Duration::from_millis(900)).await;

    let still_running = !rig.done.is_finished();

    drop(watching);
    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(still_running);
}

#[tokio::test]
async fn an_idle_terminal_wakes_no_sampler_until_it_prints_again() {
    let rig = start();

    type_line(&rig.session, "c", 0, "echo hi-$((1+1))\n").await;
    output_has(&rig.session, "hi-2\r\n").await;
    tokio::time::sleep(Duration::from_millis(1200)).await;

    let settled = rig.session.tracked.samples();

    tokio::time::sleep(Duration::from_millis(1500)).await;

    let idle = rig.session.tracked.samples();

    type_line(&rig.session, "c", 1, "echo again-$((1+1))\n").await;
    output_has(&rig.session, "again-2\r\n").await;
    tokio::time::sleep(Duration::from_millis(1200)).await;

    assert_eq!(settled, idle, "an idle terminal sampled");
    assert!(settled > 0 && rig.session.tracked.samples() > idle);
    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
}

#[tokio::test]
async fn a_shell_that_exits_alone_takes_its_job_in_another_group_with_it() {
    let rig = start();

    type_line(
        &rig.session,
        "c",
        0,
        "set -m; sleep 999 & printf 'j%sb=%s\\n' o $!\n",
    )
    .await;

    let text = output_has(&rig.session, "job=").await;
    let job: u32 = text
        .lines()
        .filter_map(|line| line.split_once("job=").map(|(_, digits)| digits.trim()))
        .find_map(|digits| digits.parse().ok())
        .unwrap();

    tokio::time::sleep(Duration::from_millis(1500)).await;
    type_line(&rig.session, "c", 1, "exit 0\n").await;

    let end = rig.done.await.unwrap();

    tokio::time::sleep(Duration::from_millis(200)).await;
    let alive = crate::process::marker::read_start_marker(job)
        .unwrap()
        .is_some();

    assert_eq!(end.reason, EndReason::Exited);
    assert!(!alive, "the job in its own group outlived the shell");
}
