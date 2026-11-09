use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{ORIGIN, Rig, accepted, created, down, rig_in, settle};

fn input() -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new()).unwrap()
}

fn lock_dir(path: &std::path::Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

fn pairing_id(rig: &Rig) -> String {
    rig.session
        .lock()
        .pairing
        .as_ref()
        .unwrap()
        .pairing_id
        .clone()
}

#[tokio::test(start_paused = true)]
async fn a_failed_confirmation_write_releases_the_intent_for_a_retry() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    let once = AtomicBool::new(true);
    let rig = rig_in(dir, move |request, _| {
        match request.path.ends_with("/commands") {
            true => accepted(),
            false => {
                if once.swap(false, Ordering::SeqCst) {
                    lock_dir(&path, 0o555);
                }

                created()
            }
        }
    });
    let first = rig.session.create_chat(input()).await;

    lock_dir(rig._dir.path(), 0o755);

    let kept = rig.session.outbox.pending(ORIGIN).unwrap();

    assert!(first.is_err());
    assert!(kept[0].create.is_some() && !kept[0].in_flight);

    let chat = rig.session.create_chat(input()).await.unwrap();

    settle().await;

    assert_eq!(chat, kept[0].conversation_id);
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn after_a_restart_the_saved_intent_is_found_and_typing_it_again_makes_no_second_chat() {
    let first = rig_in(tempfile::tempdir().unwrap(), |_, _| down());
    let pairing = pairing_id(&first);

    let _ = first.session.create_chat(input()).await;

    let kept = first.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let Rig { _dir, session, .. } = first;

    drop(session);

    let relaunched = rig_in(_dir, |request, _| {
        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });

    relaunched
        .session
        .lock()
        .pairing
        .as_mut()
        .unwrap()
        .pairing_id = pairing;
    relaunched.session.outbox.reopen_stalled("").unwrap();

    let resumed = relaunched.session.resumed_new_chat();
    let typed = relaunched.session.create_chat(input()).await.unwrap();

    settle().await;

    assert!(resumed.is_none(), "a held intent is not in flight");
    assert_eq!(typed, kept.conversation_id);
    assert!(
        relaunched
            .creates()
            .iter()
            .all(|each| each["conversation_id"] == kept.conversation_id.as_str())
    );
    assert_eq!(relaunched.commands().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_restored_sheet_sees_the_create_under_way_and_waits_for_it() {
    let first = rig_in(tempfile::tempdir().unwrap(), |_, _| down());
    let pairing = pairing_id(&first);
    let facts = first.session.pairing_facts().unwrap();
    let ids = (
        markhor_contract::ids::ConversationId::new_v7(),
        markhor_contract::ids::CommandId::new_v7(),
    );

    first.session.save_intent(&input(), ids, &facts).unwrap();
    first.session.outbox.end_attempt(&ids.1.to_string());

    let Rig { _dir, session, .. } = first;

    drop(session);

    let relaunched = rig_in(_dir, |request, _| {
        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });

    relaunched
        .session
        .lock()
        .pairing
        .as_mut()
        .unwrap()
        .pairing_id = pairing;

    let resumed = relaunched.session.resumed_new_chat().unwrap();

    assert_eq!(resumed.chat_id, ids.0.to_string());
    assert_eq!(resumed.text, "first words");

    relaunched.session.wake_delivery();

    let session = Arc::clone(&relaunched.session);
    let chat = session.await_new_chat(&resumed.chat_id).await.unwrap();

    assert_eq!(chat, ids.0.to_string());
}

#[tokio::test(start_paused = true)]
async fn a_resumed_start_keeps_its_acp_agent_model_and_base() {
    let first = rig_in(tempfile::tempdir().unwrap(), |_, _| down());
    let pairing = pairing_id(&first);
    let facts = first.session.pairing_facts().unwrap();
    let ids = (
        markhor_contract::ids::ConversationId::new_v7(),
        markhor_contract::ids::CommandId::new_v7(),
    );
    let mut chat = input();

    chat.harness = markhor_contract::harness::Harness::Acp;
    chat.acp_agent = Some(markhor_contract::acp_agent::AcpAgentId::parse("gemini").unwrap());
    chat.model = Some("fast".into());
    chat.base = Some("develop".into());

    first.session.save_intent(&chat, ids, &facts).unwrap();
    first.session.outbox.end_attempt(&ids.1.to_string());

    let Rig { _dir, session, .. } = first;

    drop(session);

    let relaunched = rig_in(_dir, |_, _| down());

    relaunched
        .session
        .lock()
        .pairing
        .as_mut()
        .unwrap()
        .pairing_id = pairing;

    let resumed = relaunched.session.resumed_new_chat().unwrap();

    assert_eq!(resumed.acp_agent.as_deref(), Some("gemini"));
    assert_eq!(resumed.model.as_deref(), Some("fast"));
    assert_eq!(resumed.base_branch.as_deref(), Some("develop"));
}
