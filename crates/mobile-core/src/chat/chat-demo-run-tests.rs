use crate::chat::chat_demo_tests::chat;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendMode;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::ffi::ffi_records_inbox::CardStatus;

#[tokio::test]
async fn a_send_for_a_stale_run_is_run_changed_and_never_falls_back() {
    let handle = chat(6).await;

    handle
        .send("go".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();

    let stale = handle
        .send("x".into(), vec![], SendMode::Steer, Some("old-run".into()))
        .await;
    let stop = handle.stop("old-run".into()).await;
    let now = handle
        .send_queued_now("nope".into(), Some("old-run".into()))
        .await;

    assert!(matches!(stale, Err(CoreError::RunChanged)));
    assert!(matches!(stop, Err(CoreError::RunChanged)));
    assert!(matches!(now, Err(CoreError::RunChanged)));
}

#[tokio::test]
async fn steering_an_idle_chat_is_refused_not_queued() {
    let handle = chat(6).await;
    let sent = handle
        .send("go".into(), vec![], SendMode::Steer, None)
        .await;

    assert!(sent.is_err() || !handle.composer_state(String::new(), 0).unwrap().running);
}

#[tokio::test]
async fn send_now_runs_the_full_steer_gate() {
    let handle = chat(6).await;

    handle
        .send("go".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();

    let run = handle
        .composer_state(String::new(), 0)
        .unwrap()
        .stop_run_id
        .unwrap();
    let queued = handle
        .send("later".into(), vec![], SendMode::Queue, Some(run.clone()))
        .await
        .unwrap();
    let state = handle.composer_state(String::new(), 0).unwrap();

    assert!(state.queued[0].can_send_now);
    handle
        .send_queued_now(queued.command_id, Some(run))
        .await
        .unwrap();
}

#[tokio::test]
async fn resolutions_follow_the_state_and_reject_the_rest() {
    let handle = chat(5).await;
    let state = handle.composer_state(String::new(), 0).unwrap();
    let failed = state
        .queued
        .iter()
        .find(|item| item.state == SendState::Failed)
        .unwrap();

    assert_eq!(
        failed.resolutions,
        [SendResolution::Retry, SendResolution::Cancel]
    );
    assert!(
        handle
            .resolve_send(failed.command_id.clone(), SendResolution::MarkDone)
            .await
            .is_err()
    );

    let unknown = "unknown-demo".to_owned();

    assert!(
        handle
            .resolve_send(unknown.clone(), SendResolution::Retry)
            .await
            .is_err()
    );
    handle
        .resolve_send(unknown, SendResolution::MarkDone)
        .await
        .unwrap();
    handle
        .resolve_send(failed.command_id.clone(), SendResolution::Cancel)
        .await
        .unwrap();
    assert!(matches!(
        handle
            .resolve_send("missing".into(), SendResolution::Cancel)
            .await,
        Err(CoreError::NotPending)
    ));
}

#[tokio::test]
async fn the_header_status_is_the_inbox_cards_status() {
    let handle = chat(1).await;

    assert_eq!(handle.header().unwrap().status, CardStatus::NeedsYou);
}

#[tokio::test]
async fn a_first_pull_is_a_reset_with_the_keys_under_one_revision() {
    let handle = chat(5).await;
    let delta = handle.rows_since(0);

    assert!(delta.reset);
    assert_eq!(delta.keys, handle.row_keys());
    assert_eq!(delta.total as usize, delta.keys.len());
    assert!(handle.rows_since(delta.revision).keys.is_empty());
}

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
