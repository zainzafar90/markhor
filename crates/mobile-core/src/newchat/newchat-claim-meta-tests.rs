use markhor_contract::ids::{AttachmentId, ConversationId};

use crate::cache::cache_outbox::StoredFile;
use crate::chat::chat_live_source::Source;
use crate::chat::chat_open::open;
use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{accepted, created, rig};
use crate::wire::wire_stub::ok;

const PROJECT: &str = "01920000-0000-7000-8000-000000001001";
const FILE: &str = "01920000-0000-7000-8000-00000000f001";
const READY: &str = include_str!("../../../contract/fixtures/reply-attachment-status.json");

fn staging() -> NewChat {
    NewChat::for_files(Some(PROJECT.into()), AgentKind::Codex, None).unwrap()
}

fn sent() -> NewChat {
    let files = vec![FILE.into()];

    NewChat::parse(Some(PROJECT.into()), AgentKind::Codex, "look".into(), files).unwrap()
}

fn photo() -> StoredFile {
    StoredFile {
        attachment_id: FILE.to_owned(),
        name: "photo.png".to_owned(),
        mime: "image/png".to_owned(),
        is_image: true,
        size: 9,
    }
}

#[tokio::test(start_paused = true)]
async fn dismissal_between_claim_and_save_keeps_the_file_details() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });
    let chat = rig.session.new_chat_for_files(staging()).await.unwrap();
    let staged = ConversationId(chat.parse().unwrap());
    let facts = rig.session.pairing_facts().unwrap();

    {
        let mut memo = rig.session.new_chat.lock().unwrap();

        memo.note_file(staged, AttachmentId(FILE.parse().unwrap()));
        memo.note_meta(staged, photo());
    }

    let key = sent().key(&facts.pairing_id);
    let (ids, claim) = rig.session.new_chat_ids(&facts, &sent(), &key).unwrap();

    rig.session
        .drop_staged_chat(&chat, Some(&chat), None)
        .await
        .unwrap();

    let record = rig.session.save_intent(&sent(), ids, &facts).unwrap();

    drop(claim);

    let file = &record.files[0];

    assert_eq!(
        (file.name.as_str(), file.mime.as_str(), file.size),
        ("photo.png", "image/png", 9)
    );
}

#[tokio::test(start_paused = true)]
async fn dismissal_without_a_claim_clears_the_details() {
    let rig = rig(|_, _| created());
    let chat = rig.session.new_chat_for_files(staging()).await.unwrap();
    let staged = ConversationId(chat.parse().unwrap());

    rig.session
        .new_chat
        .lock()
        .unwrap()
        .note_meta(staged, photo());
    rig.session
        .drop_staged_chat(&chat, Some(&chat), None)
        .await
        .unwrap();

    assert!(rig.session.new_chat.lock().unwrap().meta_of(FILE).is_none());
}

#[tokio::test(start_paused = true)]
async fn a_live_upload_records_its_details_in_the_session() {
    let ready = READY.replace("uploading", "ready");
    let rig = rig(
        move |request, _| match request.path.ends_with("/attachments") {
            true => ok(&ready),
            false => created(),
        },
    );
    let chat = rig.session.new_chat_for_files(staging()).await.unwrap();
    let ctx = open(rig.session.clone(), &chat).unwrap();
    let id = ctx
        .upload_real(
            Source::Bytes(vec![7; 9]),
            "photo.png",
            "image/png",
            None,
            None,
        )
        .await
        .unwrap();
    let kept = rig.session.new_chat.lock().unwrap().meta_of(&id).unwrap();

    assert_eq!(
        (
            kept.name.as_str(),
            kept.mime.as_str(),
            kept.size,
            kept.attachment_id
        ),
        ("photo.png", "image/png", 9, id)
    );
}
