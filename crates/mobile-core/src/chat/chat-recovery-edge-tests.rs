use std::sync::{Arc, OnceLock};

use markhor_contract::ids::AttachmentId;

use crate::cache::cache_outbox::StoredFile;
use crate::chat::chat_composer::{Facts, compose};
use crate::chat::chat_delivery_kit::{CHAT, accepted, command, down, exhaust, rig};
use crate::chat::chat_open::open;
use crate::chat::chat_project_bits::send_state;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::{RowBody, SendState};
use crate::ffi::ffi_records_composer::SendMode;
use crate::session::session_core::Session;
use crate::wire::wire_stub::Stub;
use crate::wire::wire_transport::Transport;

const ATTACHMENT: &str = "01920000-0000-7000-8000-0000000000a1";
const FACTS: Facts = Facts {
    can_steer: false,
    offline: false,
    awaiting_user: false,
};

#[tokio::test(start_paused = true)]
async fn an_unreadable_outbox_is_shown_as_an_error_and_blocks_sending() {
    let rig = rig(|_, _| accepted());

    std::fs::write(rig.dir.path().join("outbox.json"), "{broken").unwrap();
    rig.session.outbox.forget_cache();

    let reopened = open(rig.session.clone(), CHAT).unwrap();
    let composer = compose(&reopened.lock(), &FACTS, "hello", 0);
    let sent = reopened
        .send_real(&FACTS, "hello".into(), vec![], SendMode::Queue, None)
        .await;

    assert!(
        composer
            .blocked_reason
            .is_some_and(|reason| reason.contains("could not be read"))
    );
    assert!(!composer.can_send);
    assert!(matches!(sent, Err(CoreError::Storage { .. })));
    assert!(
        rig.dir.path().join("outbox.json").exists(),
        "the file is kept"
    );
    assert_eq!(rig.posts(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_pending_row_keeps_the_real_attachment_names() {
    let rig = rig(|_, _| down());
    let id = AttachmentId::new_v7();
    let mut sent = command("see this");

    sent.attachments = vec![id];
    rig.ctx.lock().live.staged.insert(
        id.to_string(),
        StoredFile {
            attachment_id: id.to_string(),
            name: "report.pdf".into(),
            mime: "application/pdf".into(),
            is_image: false,
            size: 2048,
        },
    );
    rig.ctx.queue_pending(sent.clone()).unwrap();
    exhaust().await;

    let key = format!("cmd:{}", sent.command_id);
    let state = rig.ctx.lock();
    let Some(RowBody::User { attachments, .. }) = state.rows.get(&key).map(|row| row.body.clone())
    else {
        panic!("no pending row");
    };

    assert_eq!(attachments[0].name, "report.pdf");
    assert_eq!(attachments[0].size, 2048);
    drop(state);

    /* and a relaunch still has them */
    let reopened = open(rig.session.clone(), CHAT).unwrap();

    assert_eq!(reopened.lock().live.pending[0].files[0].name, "report.pdf");
}

#[tokio::test(start_paused = true)]
async fn a_reconnect_during_the_attempts_earns_one_more_round_before_held() {
    let rig = rig(|_, count| if count <= 8 { down() } else { accepted() });
    let sent = command("flaky");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    /* the network returns while the first round of attempts is running */
    rig.session.wake_delivery();
    exhaust().await;
    exhaust().await;

    assert_eq!(rig.posts(), 9, "the extra round went out");
    assert_eq!(
        rig.state_of(&id),
        Some(send_state(
            markhor_contract::command::CommandStatus::Queued,
            false
        ))
    );
}

#[tokio::test(start_paused = true)]
async fn without_a_reconnect_the_first_round_ends_held() {
    let rig = rig(|_, _| down());
    let sent = command("stays down");
    let id = sent.command_id;

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;
    exhaust().await;

    assert_eq!(rig.posts(), 8);
    assert_eq!(rig.state_of(&id), Some(SendState::Unconfirmed));
}

#[tokio::test(start_paused = true)]
async fn a_result_for_an_old_identity_is_not_applied() {
    let rig = rig(|_, _| down());
    let pinned = rig.ctx.pinned().unwrap();

    /* the pairing generation moves on while the request is out */
    rig.session.install(None);

    assert!(rig.ctx.settle(&pinned, Ok(1)).is_err());
}

#[tokio::test(start_paused = true)]
async fn a_download_stops_when_the_pairing_ends_and_leaves_no_part_file() {
    let rig = rig(|_, _| down());
    let dest = rig.dir.path().join("saved.txt");
    let session: Arc<OnceLock<Arc<Session>>> = Arc::default();
    let hook = Arc::clone(&session);
    let stub = Stub::new(|_, _| down())
        .serving(b"secret bytes")
        .on_fetch(move || hook.get().unwrap().forget().unwrap());

    session.set(Arc::clone(&rig.session)).ok();
    rig.session.install(Some(Arc::new(Transport::Stub(stub))));

    let result = rig.ctx.file_real(ATTACHMENT, dest.to_str().unwrap()).await;

    assert!(result.is_err());
    assert!(!dest.exists());
    assert!(std::fs::read_dir(rig.dir.path()).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".part")
    }));
}
