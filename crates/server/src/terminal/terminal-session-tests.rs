use std::time::Duration;

use markhor_contract::terminal::EndReason;

use crate::terminal::ring::Read;
use crate::terminal::session_input::InputError;
use crate::terminal::test_rig::{output_has, start, type_line};

#[tokio::test]
async fn a_retried_write_is_typed_once() {
    let rig = start();
    let line = "echo mark-$((1+1))\n";

    assert!(type_line(&rig.session, "c", 0, line).await.applied);

    let again = type_line(&rig.session, "c", 0, line).await;
    let text = output_has(&rig.session, "mark-2\r\n").await;

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(!again.applied);
    assert_eq!(again.next_seq, 1);
    assert_eq!(text.matches("mark-2\r\n").count(), 1, "{text}");
}

#[tokio::test]
async fn a_write_over_64_kib_is_refused() {
    let rig = start();
    let big = vec![b'a'; 64 * 1024 + 1];
    let refused = rig.session.input("c", 0, &big, || true).await;

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(matches!(refused, Err(InputError::TooLarge)));
}

#[tokio::test]
async fn more_than_200_writes_in_a_second_are_limited() {
    let rig = start();
    let mut limited = false;

    for seq in 0..260 {
        if let Err(InputError::Limited { .. }) = rig.session.input("c", seq, b"x", || true).await {
            limited = true;
            break;
        }
    }

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(limited);
}

#[tokio::test]
async fn input_after_the_end_is_refused() {
    let rig = start();

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();

    let refused = rig.session.input("c", 0, b"ls\n", || true).await;

    assert!(matches!(refused, Err(InputError::Ended)));
}

#[tokio::test]
async fn output_is_kept_for_a_viewer_that_arrives_later() {
    let rig = start();

    type_line(&rig.session, "c", 0, "echo late-$((2*3))\n").await;
    output_has(&rig.session, "late-6\r\n").await;

    let read = rig.session.shared.read(0, 1 << 20);

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(matches!(read, Read::Bytes { .. }));
}

#[tokio::test]
async fn a_busy_shell_is_reported_busy_so_close_can_ask() {
    let rig = start();

    type_line(&rig.session, "c", 0, "sleep 30\n").await;

    let mut busy = false;

    for _ in 0..200 {
        busy = rig.session.info().busy;

        if busy {
            break;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(busy);
}

#[tokio::test]
async fn a_write_that_waited_is_dropped_when_access_ended_meanwhile() {
    let rig = start();
    let session = rig.session.clone();
    let holder = rig.session.clone();
    let held = holder.input.lock().await;
    let waiting = tokio::spawn(async move {
        session
            .input("c", 0, b"echo nope-$((1+1))\n", || false)
            .await
    });

    tokio::time::sleep(Duration::from_millis(100)).await;
    drop(held);

    let refused = waiting.await.unwrap();

    type_line(&rig.session, "d", 0, "echo after-$((2+2))\n").await;

    let text = output_has(&rig.session, "after-4\r\n").await;

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(matches!(refused, Err(InputError::Revoked)));
    assert!(!text.contains("nope-2"), "{text}");
}

#[tokio::test]
async fn a_write_that_did_not_wait_needs_no_recheck() {
    let rig = start();
    let typed = rig
        .session
        .input("c", 0, b"echo quick-$((3+3))\n", || false)
        .await;

    output_has(&rig.session, "quick-6\r\n").await;

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(typed.unwrap().applied);
}

#[tokio::test]
async fn a_background_job_at_an_idle_prompt_counts_as_busy_so_close_asks() {
    let rig = start();

    type_line(&rig.session, "c", 0, "sleep 30 &\n").await;
    type_line(&rig.session, "c", 1, "echo prompt-$((3*3))\n").await;
    output_has(&rig.session, "prompt-9\r\n").await;

    let busy = rig.session.info_now().await.busy;

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(busy);
}

#[tokio::test]
async fn an_orphaned_prompt_helper_is_not_a_job() {
    let rig = start();

    /* like gitstatusd: the subshell exits, sleep is orphaned */
    type_line(&rig.session, "c", 0, "(sleep 30 &)\n").await;
    type_line(&rig.session, "c", 1, "echo helper-$((4*4))\n").await;
    output_has(&rig.session, "helper-16\r\n").await;

    let busy = rig.session.info_now().await.busy;

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(!busy);
}

#[tokio::test]
async fn an_idle_prompt_with_no_jobs_is_not_busy() {
    let rig = start();

    type_line(&rig.session, "c", 0, "echo quiet-$((2*2))\n").await;
    output_has(&rig.session, "quiet-4\r\n").await;

    let busy = rig.session.info_now().await.busy;

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(!busy);
}
