use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use crate::chat::chat_delivery_kit::{CHAT, Rig, ok, rig};
use crate::chat::chat_delivery_pages_kit::user_block;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_settings::PermissionKind;
use crate::wire::wire_request::Reply;

const SWITCHED: &str = include_str!("../../../contract/fixtures/reply-switch-agent.json");
const PREVIEW: &str = include_str!("../../../contract/fixtures/reply-handoff-preview.json");
const STALE: &str = include_str!("../../../contract/fixtures/reply-error-switch-stale.json");
const RUNNING: &str = include_str!("../../../contract/fixtures/reply-error-switch-running.json");

fn refused(body: &str) -> Result<Reply, String> {
    Ok(Reply {
        status: 409,
        body: body.to_owned(),
        retry_after_ms: None,
    })
}

fn body_of(rig: &Rig) -> serde_json::Value {
    let seen = rig.seen.lock().unwrap();
    let request = seen
        .iter()
        .find(|request| request.path.ends_with("/agent"))
        .unwrap();

    serde_json::from_str(request.body.as_deref().unwrap()).unwrap()
}

fn add_user_block(rig: &Rig, ordinal: u64) {
    let mut block = user_block(CommandId::new_v7(), "hi", CommandStatus::Completed);

    block.ordinal = ordinal;
    rig.ctx.lock().live.blocks.upsert(block);
}

#[tokio::test(start_paused = true)]
async fn a_switch_posts_agent_model_and_ordinal() {
    let rig = rig(|_, _| ok(SWITCHED));

    add_user_block(&rig, 7);
    rig.ctx
        .switch_real(AgentKind::Codex, None, Some("gpt-5.5".into()))
        .await
        .unwrap();

    let body = body_of(&rig);

    assert_eq!(body["harness"], "codex");
    assert_eq!(body["model"], "gpt-5.5");
    assert_eq!(body["last_ordinal"], 7);
    assert_eq!(body["fresh"], false);
}

#[tokio::test(start_paused = true)]
async fn a_switch_names_the_agent_the_chat_was_on() {
    let rig = rig(|_, _| ok(SWITCHED));
    let mut summary = crate::inbox::inbox_kit::chat(0);

    summary.conversation_id = crate::session::session_ids::conversation_id(CHAT).unwrap();
    summary.harness = markhor_contract::harness::Harness::Claude;
    summary.default_model = "opus".to_owned();
    rig.session.lock().chats = vec![summary];
    rig.ctx
        .switch_real(AgentKind::Codex, None, None)
        .await
        .unwrap();

    let expected = &body_of(&rig)["expected_agent"];

    assert_eq!(expected["harness"], "claude");
    assert_eq!(expected["model"], "opus");
}

#[tokio::test(start_paused = true)]
async fn the_default_model_is_left_out() {
    let rig = rig(|_, _| ok(SWITCHED));

    rig.ctx
        .switch_real(AgentKind::Codex, None, Some("default".into()))
        .await
        .unwrap();

    assert!(body_of(&rig).get("model").is_none());
}

#[tokio::test(start_paused = true)]
async fn no_loaded_blocks_sends_ordinal_zero() {
    let rig = rig(|_, _| ok(SWITCHED));

    rig.ctx
        .switch_real(AgentKind::Codex, None, None)
        .await
        .unwrap();

    assert_eq!(body_of(&rig)["last_ordinal"], 0);
}

#[tokio::test(start_paused = true)]
async fn a_reply_updates_the_chats_settings() {
    let rig = rig(|_, _| ok(SWITCHED));
    let done = rig
        .ctx
        .switch_real(AgentKind::Codex, None, None)
        .await
        .unwrap();

    assert_eq!(done.settings.agent, AgentKind::Codex);
    assert_eq!(done.settings.model, "gpt-5.5");
    assert_eq!(done.settings.permission, PermissionKind::Ask);
    assert!(!done.settings.plan);
    assert_eq!(rig.ctx.lock().settings.agent, AgentKind::Codex);
    assert_eq!(
        done.mode_note.as_deref(),
        Some("Ask (no plan mode on Codex)")
    );
}

#[tokio::test(start_paused = true)]
async fn a_stale_switch_shows_the_server_message() {
    let rig = rig(|_, _| refused(STALE));
    let failure = rig
        .ctx
        .switch_real(AgentKind::Codex, None, None)
        .await
        .unwrap_err();

    assert!(
        failure.to_string().contains("Pick the agent again"),
        "{failure}"
    );
    assert_eq!(rig.ctx.lock().settings.agent, AgentKind::Claude);
}

#[tokio::test(start_paused = true)]
async fn a_running_chat_shows_the_server_message() {
    let rig = rig(|_, _| refused(RUNNING));

    assert!(
        rig.ctx
            .switch_real(AgentKind::Codex, None, None)
            .await
            .is_err()
    );
}

#[tokio::test(start_paused = true)]
async fn an_acp_agent_cannot_be_picked() {
    let rig = rig(|_, _| ok(SWITCHED));

    assert!(
        rig.ctx
            .switch_real(AgentKind::Acp, None, None)
            .await
            .is_err()
    );
    assert!(rig.seen.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_pending_switch_names_the_old_agent() {
    let rig = rig(|_, _| ok(PREVIEW));
    let pending = rig.ctx.pending_real().await.unwrap().unwrap();

    assert_eq!(pending.agent, AgentKind::Claude);
    assert_eq!(pending.model, "opus");
}

#[tokio::test(start_paused = true)]
async fn a_switch_from_another_device_reaches_the_settings() {
    let rig = rig(|_, _| ok(SWITCHED));
    let mut summary = crate::inbox::inbox_kit::chat(0);

    summary.conversation_id = crate::session::session_ids::conversation_id(CHAT).unwrap();
    summary.harness = markhor_contract::harness::Harness::Codex;
    rig.session.lock().chats = vec![summary];
    rig.session.chat_list_changed();

    assert_eq!(rig.ctx.lock().settings.agent, AgentKind::Codex);
}

#[tokio::test(start_paused = true)]
async fn an_older_server_gets_the_switch_without_the_expected_agent() {
    let older = r#"{"environment_id":null,"error":"invalid","message":"Failed to deserialize the JSON body into the target type: unknown field `expected_agent`"}"#;
    let rig = rig(move |request, _| {
        let asked = request.body.as_deref().unwrap_or("");

        if request.path.ends_with("/agent") && asked.contains("expected_agent") {
            return Ok(Reply {
                status: 422,
                body: older.to_owned(),
                retry_after_ms: None,
            });
        }

        ok(SWITCHED)
    });
    let mut summary = crate::inbox::inbox_kit::chat(0);

    summary.conversation_id = crate::session::session_ids::conversation_id(CHAT).unwrap();
    rig.session.lock().chats = vec![summary];
    rig.ctx
        .switch_real(AgentKind::Codex, None, None)
        .await
        .unwrap();

    let seen = rig.seen.lock().unwrap();
    let switches: Vec<_> = seen.iter().filter(|r| r.path.ends_with("/agent")).collect();

    assert_eq!(switches.len(), 2);
    assert!(
        !switches[1]
            .body
            .as_deref()
            .unwrap()
            .contains("expected_agent")
    );
}
