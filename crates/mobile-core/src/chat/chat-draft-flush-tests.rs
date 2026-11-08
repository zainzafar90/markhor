use crate::chat::chat_delivery_kit::{down, rig};

#[tokio::test(start_paused = true)]
async fn a_draft_saved_now_is_on_disk_before_the_call_returns() {
    let rig = rig(|_, _| down());

    rig.ctx.save_draft_now("edited words").unwrap();

    let saved = std::fs::read_to_string(rig.dir.path().join("drafts.json")).unwrap();

    assert!(saved.contains("edited words"));
}
