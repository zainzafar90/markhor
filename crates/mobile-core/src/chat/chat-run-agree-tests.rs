use crate::chat::chat_demo_tests::chat;
use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_open::open;
use crate::ffi::ffi_records_inbox::CardStatus;
use crate::session::session_demo_kit::{cards, demo};

fn splits(running: bool, status: CardStatus) -> bool {
    match status {
        CardStatus::Working => !running,
        CardStatus::NeedsYou => false,
        _ => running,
    }
}

#[tokio::test]
async fn composer_and_header_agree_for_every_demo_chat() {
    let session = demo().await;
    let mut split = Vec::new();

    for card in cards(&session) {
        let handle = ChatHandle {
            ctx: open(session.clone(), &card.id).unwrap(),
        };
        let running = handle.composer_state(String::new(), 0).unwrap().running;
        let status = handle.header().unwrap().status;

        if splits(running, status) {
            split.push((card.title, running, status));
        }
    }

    assert!(split.is_empty(), "composer and header split: {split:?}");
}

#[tokio::test]
async fn a_live_run_makes_the_header_working_even_when_the_list_lags() {
    let handle = chat(5).await;

    handle.ctx.lock().running = true;

    assert_eq!(handle.header().unwrap().status, CardStatus::Working);
}
