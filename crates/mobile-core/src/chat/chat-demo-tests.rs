use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_open::open;
use crate::ffi::ffi_records_chat::{AskState, RowBody};
use crate::ffi::ffi_records_composer::SendMode;
use crate::session::session_demo_kit::demo;
use crate::session::session_ids::conversation_id;

pub async fn chat(n: u16) -> ChatHandle {
    let session = demo().await;
    let id = crate::demo::demo_ids::conversation(n).unwrap().to_string();

    conversation_id(&id).unwrap();

    ChatHandle {
        ctx: open(session, &id).unwrap(),
    }
}

pub async fn show_chat() -> ChatHandle {
    let session = demo().await;

    ChatHandle {
        ctx: open(session, crate::chat::chat_demo_show::SHOW_ID).unwrap(),
    }
}

fn kinds(handle: &ChatHandle) -> Vec<&'static str> {
    handle
        .rows(handle.row_keys())
        .iter()
        .map(|row| match row.body {
            RowBody::User { .. } => "user",
            RowBody::Assistant { .. } => "assistant",
            RowBody::Reasoning { .. } => "reasoning",
            RowBody::ToolGroup { .. } => "tools",
            RowBody::Approval { .. } => "approval",
            RowBody::Question { .. } => "question",
            RowBody::RunEnd { .. } => "end",
            RowBody::Notice { .. } => "notice",
            _ => "other",
        })
        .collect()
}

#[tokio::test]
async fn a_demo_chat_opens_with_every_row_kind() {
    let handle = chat(5).await;
    let kinds = kinds(&handle);

    for kind in [
        "user",
        "assistant",
        "reasoning",
        "tools",
        "approval",
        "question",
        "end",
        "notice",
    ] {
        assert!(kinds.contains(&kind), "{kind}");
    }

    assert_eq!(handle.header().unwrap().title, "Migrate the billing job");
}

#[tokio::test]
async fn the_pending_approval_card_carries_the_phase_one_id() {
    let handle = chat(1).await;
    let rows = handle.rows(handle.row_keys());
    let pending = rows.iter().find_map(|row| match &row.body {
        RowBody::Approval {
            approval_id,
            state: AskState::Pending,
            ..
        } => Some(approval_id.clone()),
        _ => None,
    });

    assert_eq!(
        pending.unwrap(),
        crate::demo::demo_ids::id('d', 1).unwrap().to_string()
    );
}

#[tokio::test]
async fn the_running_chat_streams_one_row_until_it_ends() {
    let handle = chat(4).await;

    assert!(handle.header().unwrap().running);

    let seen = handle.rows_since(0).revision;

    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    let delta = handle.rows_since(seen);

    assert!(delta.inserted.len() + delta.updated.len() >= 1);
    assert!(delta.removed.is_empty());

    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
    assert!(!handle.header().unwrap().running);
}

#[tokio::test]
async fn the_lab_chat_holds_six_hundred_turns_across_pages() {
    let session = demo().await;
    let handle = ChatHandle {
        ctx: open(session, "lab-600").unwrap(),
    };

    while handle.has_older() {
        handle.load_older().await.unwrap();
    }

    let users = kinds(&handle)
        .iter()
        .filter(|kind| **kind == "user")
        .count();

    assert_eq!(users, 600);
}

#[tokio::test]
async fn send_appends_a_user_row_and_queue_waits_while_running() {
    let handle = chat(6).await;
    let receipt = handle
        .send("hello".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();

    assert_eq!(receipt.mode, SendMode::Queue);
    assert!(handle.header().unwrap().running);

    let queued = handle
        .send("and then this".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();
    let state = handle.composer_state(String::new(), 0).unwrap();

    assert_eq!(state.queued.len(), 1);
    assert!(state.queued[0].can_send_now);

    handle.remove_queued(queued.command_id).unwrap();
    assert!(
        handle
            .composer_state(String::new(), 0)
            .unwrap()
            .queued
            .is_empty()
    );
    let run = handle
        .composer_state(String::new(), 0)
        .unwrap()
        .stop_run_id
        .unwrap();

    handle.stop(run).await.unwrap();
    assert!(!handle.header().unwrap().running);
}

#[tokio::test]
async fn drafts_are_kept_per_chat() {
    let handle = chat(7).await;

    handle.set_draft("half".into()).unwrap();

    assert_eq!(handle.draft(), "half");
    assert_eq!(chat(6).await.draft(), "");
}
