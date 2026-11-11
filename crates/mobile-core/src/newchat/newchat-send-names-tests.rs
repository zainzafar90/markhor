use markhor_contract::ids::AttachmentId;

use crate::cache::cache_outbox::StoredFile;
use crate::chat::chat_open::open;
use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{ORIGIN, Rig, created, down, exhaust, rig_in};

const PROJECT: &str = "01920000-0000-7000-8000-000000001001";
const KNOWN: &str = "01920000-0000-7000-8000-00000000f001";
const LOST: &str = "01920000-0000-7000-8000-00000000f002";

fn staging() -> NewChat {
    NewChat::for_files(Some(PROJECT.into()), AgentKind::Codex, None).unwrap()
}

fn sent() -> NewChat {
    let files = vec![KNOWN.into(), LOST.into()];

    NewChat::parse(Some(PROJECT.into()), AgentKind::Codex, "look".into(), files).unwrap()
}

fn photo() -> StoredFile {
    StoredFile {
        attachment_id: KNOWN.to_owned(),
        name: "../trip/photo.png".to_owned(),
        mime: "image/png".to_owned(),
        is_image: true,
        size: 9,
    }
}

fn stage_known_file(rig: &Rig, chat: &str) -> std::sync::Arc<crate::chat::chat_ctx::ChatCtx> {
    let ctx = open(rig.session.clone(), chat).unwrap();
    let id: AttachmentId = KNOWN.parse().map(AttachmentId).unwrap();
    let conversation = chat
        .parse()
        .map(markhor_contract::ids::ConversationId)
        .unwrap();

    ctx.lock().live.staged.insert(KNOWN.to_owned(), photo());
    ctx.session
        .new_chat
        .lock()
        .unwrap()
        .note_file(conversation, id);
    ctx.session
        .new_chat
        .lock()
        .unwrap()
        .note_file(conversation, LOST.parse().map(AttachmentId).unwrap());

    ctx
}

#[tokio::test(start_paused = true)]
async fn a_new_chat_send_keeps_real_file_names_after_a_relaunch() {
    let first = rig_in(tempfile::tempdir().unwrap(), |request, _| {
        match request.path.ends_with("/commands") {
            true => down(),
            false => created(),
        }
    });
    let chat = first.session.new_chat_for_files(staging()).await.unwrap();

    let _live = stage_known_file(&first, &chat);
    first.session.create_chat(sent()).await.unwrap();
    exhaust().await;

    let Rig { _dir, session, .. } = first;

    drop(session);

    let relaunched = rig_in(_dir, |_, _| down());
    let kept = relaunched.session.outbox.pending(ORIGIN).unwrap();
    let names: Vec<_> = kept[0]
        .files
        .iter()
        .map(|file| file.name.as_str())
        .collect();

    assert_eq!(names, ["photo.png", "attachment"]);
    assert!(kept[0].files[1].is_unnamed());
}

#[tokio::test(start_paused = true)]
async fn a_dropped_upload_handle_still_keeps_name_type_and_size() {
    let first = rig_in(tempfile::tempdir().unwrap(), |request, _| {
        match request.path.ends_with("/commands") {
            true => down(),
            false => created(),
        }
    });
    let chat = first.session.new_chat_for_files(staging()).await.unwrap();
    let conversation = chat
        .parse()
        .map(markhor_contract::ids::ConversationId)
        .unwrap();

    drop(stage_known_file(&first, &chat));
    first
        .session
        .new_chat
        .lock()
        .unwrap()
        .note_meta(conversation, photo());
    first.session.create_chat(sent()).await.unwrap();
    exhaust().await;

    let Rig { _dir, session, .. } = first;

    drop(session);

    let relaunched = rig_in(_dir, |_, _| down());
    let kept = relaunched.session.outbox.pending(ORIGIN).unwrap();
    let file = &kept[0].files[0];

    assert_eq!(
        (file.name.as_str(), file.mime.as_str(), file.size),
        ("photo.png", "image/png", 9)
    );
}
