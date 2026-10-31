use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use crate::chat::chat_delivery_kit::{Rig, down, ok, rig_with_pages};
use crate::chat::chat_delivery_pages_kit::page_of;
use crate::chat::chat_live_load::LOAD_TRIES;
use crate::wire::wire_request::{Reply, Request};

fn page() -> Result<Reply, String> {
    ok(&serde_json::to_string(&page_of(&[])).unwrap())
}

fn reads(rig: &Rig) -> usize {
    rig.seen
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .filter(|request| request.path.contains("/blocks"))
        .count()
}

fn loaded(rig: &Rig) -> bool {
    rig.ctx.lock().live.loaded
}

async fn wait_out_every_try() {
    tokio::time::sleep(Duration::from_secs(300)).await;
}

fn switchable() -> (
    Arc<AtomicBool>,
    impl Fn(&Request, usize) -> Result<Reply, String>,
) {
    let up = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&up);

    (up, move |_: &Request, _| {
        match flag.load(Ordering::SeqCst) {
            true => page(),
            false => down(),
        }
    })
}

#[tokio::test(start_paused = true)]
async fn a_failed_load_tries_again_by_itself() {
    let rig = rig_with_pages(|_, count| if count == 1 { down() } else { page() });

    wait_out_every_try().await;

    assert!(loaded(&rig));
}

#[tokio::test(start_paused = true)]
async fn a_load_that_keeps_failing_stops_trying() {
    let rig = rig_with_pages(|_, _| down());

    wait_out_every_try().await;

    assert_eq!(reads(&rig), LOAD_TRIES as usize);
    assert!(!loaded(&rig));
}

#[tokio::test(start_paused = true)]
async fn a_reconnect_reads_a_chat_that_never_loaded() {
    let (up, script) = switchable();
    let rig = rig_with_pages(script);

    wait_out_every_try().await;
    up.store(true, Ordering::SeqCst);
    rig.session.reload_unloaded_chats();
    wait_out_every_try().await;

    assert!(loaded(&rig));
}

#[tokio::test(start_paused = true)]
async fn a_reconnect_leaves_a_loaded_chat_alone() {
    let rig = rig_with_pages(|_, _| page());

    wait_out_every_try().await;

    let before = reads(&rig);

    rig.session.reload_unloaded_chats();
    wait_out_every_try().await;

    assert!(loaded(&rig));
    assert_eq!(reads(&rig), before);
}

#[tokio::test(start_paused = true)]
async fn a_closed_chat_stops_trying() {
    let rig = rig_with_pages(|_, _| down());
    let weak = Arc::downgrade(&rig.ctx);

    tokio::time::sleep(Duration::from_millis(10)).await;
    drop(rig.ctx);
    rig.session.reload_unloaded_chats();
    tokio::time::sleep(Duration::from_millis(10)).await;

    assert!(
        weak.upgrade().is_none(),
        "a retry must not hold the chat open"
    );
}
