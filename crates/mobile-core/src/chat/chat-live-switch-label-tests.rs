use crate::chat::chat_delivery_kit::{ok, rig};
use crate::ffi::ffi_records::AgentKind;

const SWITCHED: &str = include_str!("../../../contract/fixtures/reply-switch-agent.json");

#[tokio::test(start_paused = true)]
async fn a_switch_to_the_default_names_the_agent() {
    let body = SWITCHED.replace("\"model\": \"gpt-5.5\" }", "\"model\": \"default\" }");
    let rig = rig(move |_, _| ok(&body));
    let done = rig
        .ctx
        .switch_real(AgentKind::Codex, None, None)
        .await
        .unwrap();

    assert_eq!(done.settings.model_label, "Codex default");
}
