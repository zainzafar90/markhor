use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::newchat::newchat_choices_kit::input;
use crate::newchat::newchat_kit::{accepted, created, down, rig, settle};
use crate::wire::wire_stub::ok;

const SETTINGS: &str = include_str!("../../../contract/fixtures/reply-chat-settings.json");
const FELL_BACK: &str =
    include_str!("../../../contract/fixtures/conversation-created-reply-base-fetch.json");

#[tokio::test(start_paused = true)]
async fn the_chosen_model_stays_the_chats_default() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/settings") {
            return ok(SETTINGS);
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });

    rig.session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await
        .unwrap();
    settle().await;

    let pinned = rig.bodies("/settings");

    assert_eq!(pinned.len(), 1);
    assert_eq!(pinned[0]["default_model"], "claude-opus-5-5");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn the_first_send_does_not_wait_for_a_stalled_model_save() {
    let stalled = Arc::new(AtomicBool::new(true));
    let gate = Arc::clone(&stalled);
    let rig = rig(move |request, _| {
        if request.path.ends_with("/settings") {
            while gate.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(10));
            }

            return ok(SETTINGS);
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });

    tokio::time::timeout(
        Duration::from_secs(5),
        rig.session
            .create_chat(input(Some("claude-opus-5-5"), None)),
    )
    .await
    .unwrap()
    .unwrap();

    for _ in 0..200 {
        if !rig.commands().is_empty() {
            break;
        }

        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let sent = !rig.commands().is_empty();

    stalled.store(false, Ordering::SeqCst);

    assert!(sent);
}

#[tokio::test(start_paused = true)]
async fn no_chosen_model_changes_no_settings() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });

    rig.session.create_chat(input(None, None)).await.unwrap();
    settle().await;

    assert!(rig.bodies("/settings").is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_failed_model_change_still_starts_the_chat() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/settings") {
            return down();
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });
    let chat = rig
        .session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await;

    settle().await;

    assert!(chat.is_ok());
    assert_eq!(rig.commands().len(), 1);
    assert_eq!(rig.bodies("/settings").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_failed_model_save_is_told_once() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/settings") {
            return down();
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });
    let chat = rig
        .session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await
        .unwrap();

    settle().await;

    assert!(rig.session.take_model_note(&chat).is_some());
    assert_eq!(rig.session.take_model_note(&chat), None);
}

#[tokio::test(start_paused = true)]
async fn a_saved_model_has_no_note() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/settings") {
            return ok(SETTINGS);
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });
    let chat = rig
        .session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await
        .unwrap();

    settle().await;

    assert_eq!(rig.session.take_model_note(&chat), None);
}

#[tokio::test(start_paused = true)]
async fn a_failed_fetch_is_told_once() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => ok(FELL_BACK),
    });
    let chat = rig
        .session
        .create_chat(input(None, Some("release/1.2")))
        .await
        .unwrap();

    assert_eq!(
        rig.session.take_base_note(&chat).as_deref(),
        Some("could not reach origin; used the local copy")
    );
    assert_eq!(rig.session.take_base_note(&chat), None);
}
