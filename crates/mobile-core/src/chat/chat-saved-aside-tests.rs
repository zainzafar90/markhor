use std::sync::Arc;

use crate::chat::chat_delivery_kit::{Rig, accepted, command, rig};
use crate::chat::chat_live_open::UNREADABLE;
use crate::chat::chat_open::open;
use crate::ffi::ffi_error::CoreError;

const OTHER: &str = "01920000-0000-7000-8000-0000000000c2";

fn corrupted(rig: &Rig) {
    std::fs::write(rig.dir.path().join("outbox.json"), "{cut off").unwrap();
    rig.session.outbox.forget_cache();
}

fn composer_block(ctx: &crate::chat::chat_ctx::ChatCtx) -> Option<String> {
    ctx.lock().live.outbox_error.clone()
}

#[tokio::test]
async fn setting_the_bad_file_aside_lets_sending_resume_and_keeps_it() {
    let rig = rig(|_, _| accepted());

    corrupted(&rig);

    let ctx = open(Arc::clone(&rig.session), OTHER).unwrap();

    assert_eq!(composer_block(&ctx).as_deref(), Some(UNREADABLE));
    assert!(matches!(
        ctx.queue_pending(command("blocked")),
        Err(CoreError::Storage { .. })
    ));
    assert!(rig.session.set_aside_saved_sends().unwrap());
    assert_eq!(composer_block(&ctx), None);
    assert_eq!(
        std::fs::read_to_string(rig.dir.path().join("outbox.unreadable.json")).unwrap(),
        "{cut off"
    );
    assert!(!rig.dir.path().join("outbox.json").exists());
    ctx.queue_pending(command("resumed")).unwrap();
}

#[tokio::test]
async fn a_readable_file_is_never_set_aside() {
    let rig = rig(|_, _| accepted());

    rig.ctx.queue_pending(command("kept")).unwrap();
    rig.session.outbox.forget_cache();

    assert!(!rig.session.set_aside_saved_sends().unwrap());
    assert!(rig.dir.path().join("outbox.json").exists());
}

#[tokio::test]
async fn a_wipe_deletes_the_set_aside_file_too() {
    let rig = rig(|_, _| accepted());

    corrupted(&rig);
    rig.session.set_aside_saved_sends().unwrap();
    rig.session.outbox.wipe().unwrap();

    assert!(!rig.dir.path().join("outbox.unreadable.json").exists());
}
