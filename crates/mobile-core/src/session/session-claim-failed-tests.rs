use std::sync::atomic::Ordering;

use crate::chat::chat_delivery_kit::{down, rig};
use crate::session::session_unpair_tests::{fresh_pairing, with_unsent_data};

#[tokio::test(start_paused = true)]
async fn a_failed_re_pair_leaves_open_chats_with_their_sends_and_drafts() {
    let rig = rig(|_, _| down());

    with_unsent_data(&rig).await;

    let (next, http) = fresh_pairing();

    rig.vault.save_fails.store(true, Ordering::SeqCst);
    assert!(rig.session.adopt(&next, http).is_err());

    assert_eq!(rig.ctx.lock().live.pending.len(), 1, "its held send shows");
    assert!(rig.ctx.set_draft("typed again").is_ok(), "its draft saves");
}
