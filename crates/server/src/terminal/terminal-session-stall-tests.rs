use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::time::Duration;

use markhor_contract::terminal::EndReason;

use crate::terminal::session_input::InputError;
use crate::terminal::test_rig::{Rig, output_has, start, type_line};

const BIG: usize = 60_000;

async fn wait_until(mut done: impl FnMut() -> bool) {
    for _ in 0..200 {
        if done() {
            return;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    panic!("never happened");
}

/* a foreground job that never reads fills the tty queue; cat then counts the bytes */
async fn blocked_shell() -> (Rig, tempfile::TempDir, PathBuf) {
    let rig = start();
    let out = tempfile::tempdir().unwrap();
    let file = out.path().join("taken");
    let reader = format!("sleep 30; cat > {}\n", file.display());

    type_line(
        &rig.session,
        "c",
        0,
        "stty -icanon -echo; echo r$((40+2))\n",
    )
    .await;
    output_has(&rig.session, "r42\r\n").await;
    type_line(&rig.session, "c", 1, &reader).await;
    wait_until(|| rig.session.info().busy).await;

    (rig, out, file)
}

fn unblock(rig: &Rig) {
    /* SAFETY: a query on the master we own, then a signal to the sleeping job */
    unsafe {
        let job = libc::tcgetpgrp(rig.session.pty.master.as_raw_fd());

        libc::killpg(job, libc::SIGKILL);
    }
}

async fn retry_until_applied(rig: &Rig, payload: &[u8]) {
    for _ in 0..10 {
        match rig.session.input("c", 2, payload, || true).await {
            Ok(outcome) => {
                assert!(outcome.applied);
                return;
            }
            Err(InputError::Stalled) => {}
            Err(other) => panic!("{other:?}"),
        }
    }

    panic!("never applied");
}

async fn bytes_typed(file: &PathBuf, at_least: usize) -> u64 {
    wait_until(|| std::fs::metadata(file).is_ok_and(|meta| meta.len() >= at_least as u64)).await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    std::fs::metadata(file).unwrap().len()
}

async fn end(rig: Rig) {
    rig.session.request_end(EndReason::Closed);
    rig.done.await.unwrap();
}

#[tokio::test]
async fn a_retry_after_a_stalled_write_types_only_what_the_shell_has_not_taken() {
    let (rig, _out, file) = blocked_shell().await;
    let big = vec![b'q'; BIG];
    let stalled = rig.session.input("c", 2, &big, || true).await;

    assert!(matches!(stalled, Err(InputError::Stalled)), "{stalled:?}");

    unblock(&rig);
    retry_until_applied(&rig, &big).await;

    let typed = bytes_typed(&file, BIG).await;

    end(rig).await;
    assert_eq!(typed, BIG as u64);
}

#[tokio::test]
async fn a_write_cut_off_by_a_closed_connection_is_not_typed_again_by_the_retry() {
    let (rig, _out, file) = blocked_shell().await;
    let big = vec![b'q'; BIG];

    /* a dropped request future stands in for the client closing before the stall */
    let cut = tokio::time::timeout(
        Duration::from_millis(500),
        rig.session.input("c", 2, &big, || true),
    );

    assert!(cut.await.is_err());

    unblock(&rig);
    retry_until_applied(&rig, &big).await;

    let typed = bytes_typed(&file, BIG).await;

    end(rig).await;
    assert_eq!(typed, BIG as u64);
}

#[tokio::test]
async fn a_retry_that_is_not_the_whole_original_write_is_refused() {
    let (rig, _out, _file) = blocked_shell().await;
    let big = vec![b'q'; BIG];
    let mut other = big.clone();

    other[BIG - 1] = b'z';

    let first = rig.session.input("c", 2, &big, || true).await;
    let changed = rig.session.input("c", 2, &other, || true).await;
    let shorter = rig.session.input("c", 2, &big[..100], || true).await;

    end(rig).await;
    assert!(matches!(first, Err(InputError::Stalled)), "{first:?}");
    assert!(matches!(changed, Err(InputError::Changed)), "{changed:?}");
    assert!(matches!(shorter, Err(InputError::Changed)), "{shorter:?}");
}
