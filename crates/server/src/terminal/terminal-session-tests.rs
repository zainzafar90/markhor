use std::os::fd::AsRawFd;
use std::time::Duration;

use zenro_contract::terminal::EndReason;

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
    let refused = rig.session.input("c", 0, &big).await;

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(matches!(refused, Err(InputError::TooLarge)));
}

#[tokio::test]
async fn more_than_200_writes_in_a_second_are_limited() {
    let rig = start();
    let mut limited = false;

    for seq in 0..260 {
        if let Err(InputError::Limited { .. }) = rig.session.input("c", seq, b"x").await {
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

    let refused = rig.session.input("c", 0, b"ls\n").await;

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

async fn wait_until(mut done: impl FnMut() -> bool) {
    for _ in 0..200 {
        if done() {
            return;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    panic!("never happened");
}

#[tokio::test]
async fn a_retry_after_a_stalled_write_types_only_what_the_shell_has_not_taken() {
    let rig = start();
    let out = tempfile::tempdir().unwrap();
    let file = out.path().join("taken");
    let big = vec![b'q'; 60_000];

    type_line(
        &rig.session,
        "c",
        0,
        "stty -icanon -echo; echo r$((40+2))\n",
    )
    .await;
    output_has(&rig.session, "r42\r\n").await;

    /* a foreground job that never reads fills the tty queue */
    let reader = format!("sleep 30; cat > {}\n", file.display());

    type_line(&rig.session, "c", 1, &reader).await;
    wait_until(|| rig.session.info().busy).await;

    let stalled = rig.session.input("c", 2, &big).await;

    assert!(matches!(stalled, Err(InputError::Stalled)), "{stalled:?}");

    let rest = rig
        .session
        .input
        .lock()
        .await
        .log
        .remainder("c", &big)
        .map(<[u8]>::len);

    assert!(rest.is_some_and(|rest| rest < big.len()), "{rest:?}");

    /* SAFETY: a query on the master we own, then a signal to the sleeping job */
    unsafe {
        let job = libc::tcgetpgrp(rig.session.pty.master.as_raw_fd());

        libc::killpg(job, libc::SIGKILL);
    }

    for _ in 0..10 {
        match rig.session.input("c", 2, &big).await {
            Ok(outcome) => {
                assert!(outcome.applied);
                break;
            }
            Err(InputError::Stalled) => {}
            Err(other) => panic!("{other:?}"),
        }
    }

    wait_until(|| std::fs::metadata(&file).is_ok_and(|meta| meta.len() >= big.len() as u64)).await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    let typed = std::fs::metadata(&file).unwrap().len();

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert_eq!(typed, big.len() as u64);
}

#[tokio::test]
async fn a_retry_with_other_bytes_after_a_partial_write_is_refused() {
    let rig = start();

    rig.session.input.lock().await.log.partly_taken("c", b"ec");

    let changed = rig.session.input("c", 0, b"ls\n").await;

    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
    assert!(matches!(changed, Err(InputError::Changed)), "{changed:?}");
}
