use crate::chat::chat_demo_tests::chat;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendMode;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::ffi::ffi_records_inbox::CardStatus;

#[tokio::test]
async fn thumbnails_come_as_bytes_and_full_files_go_to_disk() {
    let handle = chat(5).await;
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("out.bin").to_str().unwrap().to_owned();

    assert!(
        !handle
            .attachment_bytes("a".into(), true)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(handle.attachment_bytes("a".into(), false).await.is_err());
    handle
        .attachment_to_file("a".into(), dest.clone())
        .await
        .unwrap();
    assert!(std::path::Path::new(&dest).exists());
}

#[tokio::test]
async fn the_header_leaves_working_when_the_run_ends() {
    let handle = chat(4).await;

    assert_eq!(handle.header().unwrap().status, CardStatus::Working);
    tokio::time::sleep(std::time::Duration::from_millis(1800)).await;
    assert_eq!(handle.header().unwrap().status, CardStatus::Done);

    let other = chat(6).await;

    other
        .send("go".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();
    assert_eq!(other.header().unwrap().status, CardStatus::Working);

    let run = other
        .composer_state(String::new(), 0)
        .unwrap()
        .stop_run_id
        .unwrap();

    other.stop(run).await.unwrap();
    assert_eq!(other.header().unwrap().status, CardStatus::Stopped);
}

#[tokio::test]
async fn steer_and_send_now_without_a_displayed_run_are_run_changed() {
    let handle = chat(6).await;

    handle
        .send("go".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();

    let steer = handle.send("x".into(), vec![], SendMode::Steer, None).await;
    let run = handle
        .composer_state(String::new(), 0)
        .unwrap()
        .stop_run_id
        .unwrap();
    let queued = handle
        .send("later".into(), vec![], SendMode::Queue, Some(run))
        .await
        .unwrap();
    let now = handle.send_queued_now(queued.command_id, None).await;

    assert!(matches!(steer, Err(CoreError::RunChanged)));
    assert!(matches!(now, Err(CoreError::RunChanged)));
}

#[tokio::test]
async fn retrying_a_failed_send_uses_a_fresh_command_id() {
    let handle = chat(5).await;
    let before = handle.composer_state(String::new(), 0).unwrap();
    let failed = before
        .queued
        .iter()
        .find(|item| item.state == SendState::Failed)
        .unwrap();
    let receipt = handle.retry_send(failed.command_id.clone()).await.unwrap();

    assert_ne!(receipt.command_id, failed.command_id);
    assert!(handle.row(format!("u:{}", receipt.command_id)).is_some());
}

#[tokio::test]
async fn resolving_an_unknown_outcome_keeps_the_row_and_its_metadata() {
    let handle = chat(5).await;
    let key = "u:unknown-demo".to_owned();
    let seen = handle.rows_since(0).revision;

    handle
        .resolve_send("unknown-demo".into(), SendResolution::Cancel)
        .await
        .unwrap();

    let Some(crate::ffi::ffi_records_chat::ChatRow {
        body: crate::ffi::ffi_records_chat::RowBody::User { state, text, .. },
        ..
    }) = handle.row(key.clone())
    else {
        panic!("the row must stay");
    };

    assert_eq!(state, SendState::Cancelled);
    assert!(text.contains("Retry the migration"));
    assert!(handle.rows_since(seen).removed.is_empty());
}

#[tokio::test]
async fn a_stopped_runs_stream_never_ends_the_next_run() {
    let handle = chat(6).await;

    handle
        .send("first".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();

    let first = handle
        .composer_state(String::new(), 0)
        .unwrap()
        .stop_run_id
        .unwrap();

    handle.stop(first).await.unwrap();
    handle
        .send("second".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(120)).await;
    assert!(handle.header().unwrap().running);
    tokio::time::sleep(std::time::Duration::from_millis(900)).await;
    assert!(!handle.header().unwrap().running);
}

#[tokio::test]
async fn steer_capability_follows_the_servers_steer_harnesses() {
    use crate::ffi::ffi_records_composer::SteerAvailability;
    use markhor_contract::harness::Harness;

    let handle = chat(4).await;
    let gate = |handle: &crate::chat::chat_handle::ChatHandle| {
        handle.composer_state("change it".into(), 0).unwrap().steer
    };

    assert!(matches!(gate(&handle), SteerAvailability::Ready { .. }));
    handle
        .ctx
        .session
        .lock()
        .steer
        .retain(|each| *each != Harness::Claude);
    assert!(matches!(
        gate(&handle),
        SteerAvailability::Hidden { reason: Some(_) }
    ));
    handle.ctx.session.lock().steer.push(Harness::Claude);
    assert!(matches!(gate(&handle), SteerAvailability::Ready { .. }));
}
