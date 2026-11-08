use std::process::Stdio;
use std::time::Duration;

use markhor_contract::agent_stdout_lines::AgentLines;
use markhor_contract::ids::NativeSessionId;
use tokio::process::Command;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep, timeout};

use crate::approval::Approvals;
use crate::drive::{Driver, Outcome};
use crate::group::ProcessGroup;
use crate::normalize::Normalizer;
use crate::reference::ReferenceGuard;
use crate::refresh_lock::{RefreshLock, SETTLE_MAX};
use crate::stdin::spawn_writer;
use crate::timeouts::Timeouts;

enum StopBy {
    Signal,
    NativeResult,
    ConsumerGone,
}

async fn interrupted_driver(stop: StopBy) {
    let result = matches!(stop, StopBy::NativeResult);
    let disconnect = matches!(stop, StopBy::ConsumerGone);
    let root = tempfile::tempdir().unwrap();
    let lock = root.path().join(".oauth_refresh.lock");

    std::fs::create_dir(&lock).unwrap();

    if result {
        std::fs::write(root.path().join("answer-interrupt"), "").unwrap();
    }

    let mut child = Command::new("/bin/sh")
        .args(["-c", include_str!("escalation-refresh-fixture.sh")])
        .current_dir(root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let group = ProcessGroup::from_leader(child.id().unwrap())
        .unwrap()
        .with_refresh(RefreshLock::in_config(Some(root.path())));
    let mut lines = AgentLines::new(child.stdout.take().unwrap());

    assert_eq!(lines.next_line().await.unwrap().as_deref(), Some("ready"));

    let (interrupt, interrupted) = watch::channel(false);
    let (_decisions, decisions) = mpsc::channel(1);
    let (_answers, answers) = mpsc::channel(1);
    let (_shutdown, shutdown) = watch::channel(());
    let (events, receiver) = mpsc::channel(32);
    let mut receiver = Some(receiver);
    let timeouts = Timeouts {
        init: Duration::from_secs(5),
        silence: Duration::from_secs(5),
        interrupt_grace: Duration::from_millis(30),
        kill_grace: Duration::from_millis(30),
        ..Timeouts::default()
    };
    let mut driver = Driver::new(
        spawn_writer(child.stdin.take().unwrap()),
        Normalizer::new(&NativeSessionId("refresh-session".into())),
        events,
        (interrupted, decisions, answers, shutdown),
        timeouts,
        "refresh-interrupt".into(),
        Approvals::new(ReferenceGuard::default()),
    );

    interrupt.send(true).unwrap();

    let drive = async {
        let outcome = driver.drive(&mut lines, &mut child, &group).await;

        if result || disconnect {
            assert!(lock.exists(), "refresh settlement blocked the driver");
        }

        outcome
    };
    let release = async {
        sleep(Duration::from_millis(80)).await;

        if disconnect {
            receiver = None;
        }

        sleep(Duration::from_millis(400)).await;

        assert!(
            !root.path().join("signalled").exists(),
            "interrupt escalation signalled during refresh"
        );

        std::fs::remove_dir(&lock).unwrap();
    };
    let (outcome, ()) = timeout(Duration::from_secs(2), async {
        tokio::join!(drive, release)
    })
    .await
    .unwrap();

    drop(receiver);

    if result || disconnect {
        assert!(matches!(
            outcome,
            Outcome::Stopped(_) | Outcome::ConsumerGone
        ));
        assert!(!root.path().join("signalled").exists());
    } else {
        assert!(root.path().join("signalled").exists());
    }

    group.kill();
    child.wait().await.unwrap();
    group.release();
}

#[tokio::test]
async fn interrupt_escalation_waits_for_refresh_before_signalling() {
    interrupted_driver(StopBy::Signal).await;
}

#[tokio::test]
async fn refresh_wait_keeps_native_result_delivery_live() {
    interrupted_driver(StopBy::NativeResult).await;
}

#[tokio::test]
async fn refresh_wait_keeps_consumer_cancellation_live() {
    interrupted_driver(StopBy::ConsumerGone).await;
}

#[tokio::test]
async fn select_cancellation_does_not_restart_the_refresh_bound() {
    let root = tempfile::tempdir().unwrap();

    std::fs::create_dir(root.path().join(".oauth_refresh.lock")).unwrap();

    let mut child = Command::new("/bin/sleep")
        .arg("5")
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let group = ProcessGroup::from_leader(child.id().unwrap())
        .unwrap()
        .with_refresh(RefreshLock::in_config(Some(root.path())));
    let at = Instant::now() - SETTLE_MAX + Duration::from_millis(80);

    timeout(Duration::from_millis(400), async {
        loop {
            tokio::select! {
                () = super::Escalation::ready(at, &group) => break,
                () = sleep(Duration::from_millis(5)) => {}
            }
        }
    })
    .await
    .unwrap();

    std::fs::remove_dir(root.path().join(".oauth_refresh.lock")).unwrap();
    group.kill();
    child.wait().await.unwrap();
    group.release();
}
