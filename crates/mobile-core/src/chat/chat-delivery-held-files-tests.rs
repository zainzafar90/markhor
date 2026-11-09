use std::sync::Arc;

use markhor_contract::ids::AttachmentId;

use crate::chat::chat_delivery_kit::{Rig, command, exhaust, rig};
use crate::chat::chat_handle::ChatHandle;
use crate::wire::wire_request::Reply;

const HUB_ONLY: &str = include_str!("../../../contract/fixtures/reply-error-hub-only.json");

fn refused() -> Result<Reply, String> {
    Ok(Reply {
        status: 403,
        body: HUB_ONLY.to_owned(),
        retry_after_ms: None,
    })
}

async fn sent_with_file(rig: &Rig) -> (String, AttachmentId) {
    let file = AttachmentId::new_v7();
    let mut sent = command("look");

    sent.attachments = vec![file];

    let id = sent.command_id.to_string();

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    (id, file)
}

fn handle(rig: &Rig) -> ChatHandle {
    ChatHandle {
        ctx: Arc::clone(&rig.ctx),
    }
}

#[tokio::test(start_paused = true)]
async fn a_refused_send_hands_its_files_back_and_restages_them() {
    let rig = rig(|_, _| refused());
    let (id, file) = sent_with_file(&rig).await;
    let held = handle(&rig).held_files(id, "look".to_owned()).unwrap();

    assert_eq!(held.len(), 1);
    assert_eq!(held[0].attachment_id, file.to_string());
    assert!(rig.ctx.lock().live.staged.contains_key(&file.to_string()));
}

#[tokio::test(start_paused = true)]
async fn a_send_that_is_not_refused_gives_no_files() {
    let rig = rig(|_, _| Err("network error".to_owned()));
    let (id, _) = sent_with_file(&rig).await;

    assert!(handle(&rig).held_files(id, "look".to_owned()).is_err());
}

#[tokio::test(start_paused = true)]
async fn edited_files_survive_a_relaunch_with_the_text() {
    let rig = rig(|_, _| refused());
    let (id, file) = sent_with_file(&rig).await;

    handle(&rig)
        .held_files(id, "look again".to_owned())
        .unwrap();
    rig.ctx.lock().live.staged.clear();

    let back = handle(&rig).draft_files();

    assert_eq!(back.len(), 1);
    assert_eq!(back[0].attachment_id, file.to_string());
    assert_eq!(rig.ctx.draft(), "look again");
    assert!(rig.ctx.lock().live.staged.contains_key(&file.to_string()));
}

#[tokio::test(start_paused = true)]
async fn a_queued_send_forgets_the_saved_files() {
    let rig = rig(|_, _| refused());
    let (id, _) = sent_with_file(&rig).await;

    handle(&rig).held_files(id, "look".to_owned()).unwrap();
    rig.ctx.forget_draft_files();

    assert!(handle(&rig).draft_files().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_second_edit_keeps_the_first_edits_files() {
    let rig = rig(|_, _| refused());
    let (first, one) = sent_with_file(&rig).await;
    let (second, two) = sent_with_file(&rig).await;

    handle(&rig).held_files(first, "a".to_owned()).unwrap();
    handle(&rig).held_files(second, "a b".to_owned()).unwrap();
    rig.ctx.lock().live.staged.clear();

    let ids: Vec<String> = handle(&rig)
        .draft_files()
        .into_iter()
        .map(|file| file.attachment_id)
        .collect();

    assert_eq!(ids, vec![one.to_string(), two.to_string()]);
}

#[tokio::test(start_paused = true)]
async fn removing_a_file_leaves_the_newer_draft_text() {
    let rig = rig(|_, _| refused());
    let (id, file) = sent_with_file(&rig).await;

    handle(&rig).held_files(id, "old".to_owned()).unwrap();
    rig.ctx.set_draft("newer").unwrap();
    rig.ctx.drop_draft_file(&file.to_string());

    assert_eq!(rig.ctx.draft(), "newer");
    assert!(handle(&rig).draft_files().is_empty());
}
