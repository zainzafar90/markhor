use crate::chat::chat_delivery_kit::{ok, rig};
use crate::ffi::ffi_records::AgentKind;

const SWITCHED: &str = include_str!("../../../contract/fixtures/reply-switch-agent.json");
const PREVIEW: &str = include_str!("../../../contract/fixtures/reply-handoff-preview.json");

fn acp_reply() -> String {
    SWITCHED.replace(
        r#""agent": { "harness": "codex", "model": "gpt-5.5" }"#,
        r#""agent": { "harness": "acp", "acp_agent": "gemini", "model": "pro" }"#,
    )
}

#[tokio::test(start_paused = true)]
async fn a_switch_to_an_acp_agent_posts_its_id() {
    let body = acp_reply();
    let rig = rig(move |_, _| ok(&body));
    let done = rig
        .ctx
        .switch_real(AgentKind::Acp, Some("gemini".into()), Some("pro".into()))
        .await
        .unwrap();
    let seen = rig.seen.lock().unwrap();
    let sent = seen.iter().find(|r| r.path.ends_with("/agent")).unwrap();
    let sent: serde_json::Value = serde_json::from_str(sent.body.as_deref().unwrap()).unwrap();

    assert_eq!(sent["harness"], "acp");
    assert_eq!(sent["acp_agent"], "gemini");
    assert_eq!(done.settings.agent, AgentKind::Acp);
    assert_eq!(done.settings.acp_agent.as_deref(), Some("gemini"));
}

#[tokio::test(start_paused = true)]
async fn an_acp_id_on_a_built_in_agent_is_refused() {
    let rig = rig(|_, _| ok(SWITCHED));
    let result = rig
        .ctx
        .switch_real(AgentKind::Codex, Some("gemini".into()), None)
        .await;

    assert!(result.is_err());
    assert!(rig.seen.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_bad_acp_id_is_refused_before_the_request() {
    let rig = rig(|_, _| ok(SWITCHED));
    let result = rig
        .ctx
        .switch_real(AgentKind::Acp, Some("../x".into()), None)
        .await;

    assert!(result.is_err());
    assert!(rig.seen.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_pending_switch_carries_the_acp_id() {
    let body = PREVIEW.replace(
        r#""from": { "harness": "claude""#,
        r#""from": { "harness": "acp", "acp_agent": "gemini""#,
    );
    let rig = rig(move |_, _| ok(&body));
    let pending = rig.ctx.pending_real().await.unwrap().unwrap();

    assert_eq!(pending.agent, AgentKind::Acp);
    assert_eq!(pending.acp_agent.as_deref(), Some("gemini"));
}
