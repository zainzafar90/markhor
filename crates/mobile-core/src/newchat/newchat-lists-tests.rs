use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_choices_kit::input;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{accepted, created, rig};
use crate::wire::wire_stub::ok;

#[tokio::test(start_paused = true)]
async fn a_replaced_pairing_refuses_the_chat() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });
    let held = NewChat {
        ticket: Some("an older pairing".into()),
        ..input(None, None)
    };

    assert!(rig.session.create_chat(held).await.is_err());
    assert!(rig.creates().is_empty());
}

#[tokio::test(start_paused = true)]
async fn the_current_pairing_starts_the_chat() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });
    let ticket = rig.session.saved_pairing().map(|each| each.credential_id);
    let held = NewChat {
        ticket,
        ..input(None, None)
    };

    assert!(rig.session.create_chat(held).await.is_ok());
}

const MODELS: &str = include_str!("../../../contract/fixtures/reply-models.json");
const UNKNOWN: &str = r#"{"environment_id":"01920000-0000-7000-8000-00000000e001","agents":[
    {"harness":"codex","source":null,"fetched_at":null,"models":null,"problem":"no list"}]}"#;

#[tokio::test(start_paused = true)]
async fn a_model_list_is_kept_for_next_time() {
    let rig = rig(|_, _| ok(MODELS));

    assert_eq!(rig.session.saved_new_chat_models(AgentKind::Codex), None);

    let fetched = rig.session.new_chat_models(AgentKind::Codex).await.unwrap();

    assert!(!fetched.models.is_empty());
    assert_eq!(
        rig.session.saved_new_chat_models(AgentKind::Codex),
        Some(fetched)
    );
}

#[tokio::test(start_paused = true)]
async fn a_list_that_comes_back_empty_keeps_the_saved_one() {
    let rig = rig(|_, count| ok(if count <= 1 { MODELS } else { UNKNOWN }));
    let first = rig.session.new_chat_models(AgentKind::Codex).await.unwrap();
    let second = rig.session.new_chat_models(AgentKind::Codex).await.unwrap();

    assert_eq!(second.models, first.models);
    assert_eq!(
        rig.session.saved_new_chat_models(AgentKind::Codex),
        Some(first)
    );
}

#[tokio::test(start_paused = true)]
async fn one_agents_list_leaves_anothers_alone() {
    let rig = rig(|request, _| {
        ok(&MODELS.replace(
            "\"codex\"",
            if request.path.contains("claude") {
                "\"claude\""
            } else {
                "\"codex\""
            },
        ))
    });

    rig.session.new_chat_models(AgentKind::Codex).await.unwrap();
    rig.session
        .new_chat_models(AgentKind::Claude)
        .await
        .unwrap();

    assert!(
        rig.session
            .saved_new_chat_models(AgentKind::Codex)
            .is_some()
    );
    assert!(
        rig.session
            .saved_new_chat_models(AgentKind::Claude)
            .is_some()
    );
}

#[tokio::test(start_paused = true)]
async fn a_wipe_forgets_the_saved_lists() {
    let rig = rig(|_, _| ok(MODELS));

    rig.session.new_chat_models(AgentKind::Codex).await.unwrap();

    let epoch = rig.session.lock().epoch;

    rig.session.wipe_caches(epoch).unwrap();

    assert_eq!(rig.session.saved_new_chat_models(AgentKind::Codex), None);
}

#[tokio::test(start_paused = true)]
async fn the_model_list_follows_the_agent() {
    let rig = rig(|request, _| {
        assert!(request.path.contains("harness=codex"));

        ok(include_str!("../../../contract/fixtures/reply-models.json"))
    });
    let shown = rig.session.new_chat_models(AgentKind::Codex).await.unwrap();

    assert_eq!(shown.agent, AgentKind::Codex);
}
