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
    let held = handle(&rig).held_files(id).unwrap();

    assert_eq!(held.len(), 1);
    assert_eq!(held[0].attachment_id, file.to_string());
    assert!(rig.ctx.lock().live.staged.contains_key(&file.to_string()));
}

#[tokio::test(start_paused = true)]
async fn a_send_that_is_not_refused_gives_no_files() {
    let rig = rig(|_, _| Err("network error".to_owned()));
    let (id, _) = sent_with_file(&rig).await;

    assert!(handle(&rig).held_files(id).is_err());
}
