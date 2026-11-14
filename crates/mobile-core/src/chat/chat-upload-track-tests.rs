use std::sync::Arc;

use markhor_contract::command::SubmitCommand;
use markhor_contract::ids::{AttachmentId, CommandId};

use crate::chat::chat_delivery_kit::{Rig, accepted, command, exhaust, rig};
use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_upload_phase::UploadPhase;
use crate::ffi::ffi_records_chat::RowBody;

fn with_files(files: &[AttachmentId]) -> SubmitCommand {
    let mut sent = command("look");

    sent.attachments = files.to_vec();

    sent
}

fn uploading(sent: u64) -> UploadPhase {
    UploadPhase::Uploading { sent, total: 100 }
}

fn phases(rig: &Rig, id: &CommandId) -> Option<Vec<UploadPhase>> {
    let handle = ChatHandle {
        ctx: Arc::clone(&rig.ctx),
    };
    let key = format!("cmd:{id}");

    handle
        .rows(handle.row_keys())
        .into_iter()
        .find(|row| row.key == key)
        .and_then(|row| match row.body {
            RowBody::User { attachments, .. } => {
                Some(attachments.into_iter().map(|file| file.upload).collect())
            }
            _ => None,
        })
}

#[tokio::test(start_paused = true)]
async fn a_send_with_an_uploading_image_shows_at_once_and_goes_when_it_lands() {
    let rig = rig(|_, _| accepted());
    let file = AttachmentId::new_v7();
    let sent = with_files(&[file]);
    let id = sent.command_id;

    rig.ctx.set_phase(&file.to_string(), uploading(10));

    assert!(rig.ctx.hold_for_uploads(&sent));
    exhaust().await;

    assert_eq!(phases(&rig, &id), Some(vec![uploading(10)]));
    assert_eq!(rig.posts(), 0);

    rig.ctx.set_phase(&file.to_string(), uploading(60));

    assert_eq!(phases(&rig, &id), Some(vec![uploading(60)]));

    rig.ctx.set_phase(&file.to_string(), UploadPhase::Ready);
    exhaust().await;

    assert_eq!(rig.posts(), 1);
    assert_eq!(phases(&rig, &id), Some(vec![UploadPhase::Ready]));
}

#[tokio::test(start_paused = true)]
async fn one_failed_image_holds_the_send_and_never_blocks_the_others() {
    let rig = rig(|_, _| accepted());
    let (good, bad) = (AttachmentId::new_v7(), AttachmentId::new_v7());
    let sent = with_files(&[good, bad]);
    let id = sent.command_id;
    let failed = UploadPhase::Failed {
        reason: "offline".into(),
    };

    rig.ctx.set_phase(&good.to_string(), uploading(5));
    rig.ctx.set_phase(&bad.to_string(), uploading(5));
    assert!(rig.ctx.hold_for_uploads(&sent));

    rig.ctx.set_phase(&bad.to_string(), failed.clone());
    rig.ctx.set_phase(&good.to_string(), UploadPhase::Ready);
    exhaust().await;

    assert_eq!(rig.posts(), 0);
    assert_eq!(phases(&rig, &id), Some(vec![UploadPhase::Ready, failed]));

    rig.ctx.set_phase(&bad.to_string(), uploading(0));
    rig.ctx.set_phase(&bad.to_string(), UploadPhase::Ready);
    exhaust().await;

    assert_eq!(rig.posts(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_waiting_send_can_be_given_up() {
    let rig = rig(|_, _| accepted());
    let file = AttachmentId::new_v7();
    let sent = with_files(&[file]);
    let id = sent.command_id;

    rig.ctx.set_phase(&file.to_string(), uploading(1));
    assert!(rig.ctx.hold_for_uploads(&sent));
    assert!(rig.ctx.cancel_waiting(&id.to_string()));
    assert_eq!(phases(&rig, &id), None);
    assert!(!rig.ctx.cancel_waiting(&id.to_string()));

    rig.ctx.set_phase(&file.to_string(), UploadPhase::Ready);
    exhaust().await;

    assert_eq!(rig.posts(), 0);
}

#[tokio::test(start_paused = true)]
async fn ready_or_unknown_images_are_not_held() {
    let rig = rig(|_, _| accepted());
    let ready = AttachmentId::new_v7();

    rig.ctx.set_phase(&ready.to_string(), UploadPhase::Ready);

    assert!(!rig.ctx.hold_for_uploads(&with_files(&[ready])));
    assert!(
        !rig.ctx
            .hold_for_uploads(&with_files(&[AttachmentId::new_v7()]))
    );
    assert!(!rig.ctx.hold_for_uploads(&with_files(&[])));
}

#[tokio::test(start_paused = true)]
async fn an_error_before_the_upload_began_still_fails_the_tile() {
    let rig = rig(|_, _| accepted());
    let file = AttachmentId::new_v7();
    let refused = Err(crate::ffi::ffi_error::CoreError::invalid("too large"));

    assert!(rig.ctx.note_failed(Some(file), refused).is_err());
    assert!(matches!(
        rig.ctx.lock().live.uploads.get(&file.to_string()),
        Some(UploadPhase::Failed { .. })
    ));
    assert!(rig.ctx.note_failed(None, Ok("a".into())).is_ok());
}
