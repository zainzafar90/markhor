use std::sync::{Arc, Mutex, PoisonError};

use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::{CommandId, ConversationId, EnvironmentId};

use crate::cache::cache_outbox::StoredSend;
use crate::chat::chat_open::open;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{
    ORIGIN, Rig, accepted, created, down, exhaust, rig, rig_in, settle,
};

fn input() -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new()).unwrap()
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
async fn the_intent_is_on_disk_before_the_create_goes_out() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("outbox.json");
    let at_create = Arc::new(Mutex::new(None));
    let seen = Arc::clone(&at_create);
    let rig = rig_in(dir, move |request, _| {
        if !request.path.ends_with("/commands") {
            *seen.lock().unwrap_or_else(PoisonError::into_inner) =
                std::fs::read_to_string(&path).ok();
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });
    let chat = rig.session.create_chat(input()).await.unwrap();
    let saved = at_create
        .lock()
        .unwrap()
        .clone()
        .expect("a file at create time");

    assert!(saved.contains("first words") && saved.contains(&chat));
    assert!(saved.contains("\"create\""), "the create is still owed");
}

#[tokio::test(start_paused = true)]
async fn a_kill_before_the_create_is_confirmed_creates_and_sends_once_on_relaunch() {
    let first = rig(|_, _| down());
    let pairing = pairing_id(&first);
    let chat = ConversationId::new_v7();
    let command = CommandId::new_v7();
    let send = SubmitCommand {
        command_id: command,
        kind: CommandKind::QueueNext,
        text: "saved before the kill".into(),
        settings: CommandSettings::default(),
        expected_run_id: None,
        expected_environment_id: Some(EnvironmentId::new_v7()),
        attachments: Vec::new(),
        images_as_files: false,
    };
    let item = StoredSend::new(
        ORIGIN.into(),
        pairing.clone(),
        chat.to_string(),
        send,
        Vec::new(),
    )
    .with_create(input().body(chat));
    let generation = first.session.outbox.generation();

    first.session.outbox.add(item, generation).unwrap();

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
    relaunched.session.wake_delivery();
    settle().await;

    let creates = relaunched.creates();
    let sent = relaunched.commands();

    assert_eq!(creates.len(), 1);
    assert_eq!(creates[0]["conversation_id"], chat.to_string());
    assert_eq!(sent.len(), 1, "sent once");
    assert_eq!(sent[0]["command_id"], command.to_string());
    assert!(
        relaunched
            .session
            .outbox
            .pending(ORIGIN)
            .unwrap()
            .is_empty()
    );
}

#[tokio::test(start_paused = true)]
async fn a_failed_create_leaves_no_intent_behind() {
    let rig = rig(|_, _| down());
    let result = rig.session.create_chat(input()).await;

    exhaust().await;

    assert!(matches!(result, Err(CoreError::Offline { .. })));
    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_unpair_during_create_retries_stops_them_and_sends_nothing() {
    let rig = rig(|_, _| down());
    let session = Arc::clone(&rig.session);
    let task = tokio::spawn(async move { session.create_chat(input()).await });

    tokio::time::sleep(std::time::Duration::from_secs(1)).await;

    let epoch = rig.session.lock().epoch;

    assert!(rig.session.unpaired_if(epoch));

    let result = task.await.unwrap();

    exhaust().await;

    assert!(result.is_err());
    assert!(rig.creates().len() <= 2, "the retries stopped");
    assert!(rig.commands().is_empty());
}

#[tokio::test(start_paused = true)]
async fn no_chat_starts_without_a_current_environment() {
    let rig = rig(|_, _| created());

    rig.session.lock().forget_server_data();

    let result = rig.session.create_chat(input()).await;

    assert!(matches!(result, Err(CoreError::Offline { .. })));
    assert!(rig.creates().is_empty());
    assert!(rig.session.agent_options().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_chat_already_open_shows_the_saved_first_message() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => down(),
        false => created(),
    });
    let new_chat = input();
    let key = new_chat.key(&pairing_id(&rig));
    let (chat, command) = rig.session.new_chat.lock().unwrap().ids_for(&key);
    let ctx = open(Arc::clone(&rig.session), &chat.to_string()).unwrap();

    rig.session.create_chat(new_chat).await.unwrap();

    let shown = ctx
        .lock()
        .live
        .pending
        .iter()
        .any(|each| each.command.command_id == command);

    assert!(shown, "the pending row is in the open chat");
}
