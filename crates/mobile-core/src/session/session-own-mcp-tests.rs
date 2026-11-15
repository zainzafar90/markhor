use markhor_contract::agent_mcp::ProjectAgentToolsReply;

use crate::session::session_demo_kit::demo;
use crate::session::session_own_mcp::with_own_mcp;

const IDS: &str = r#""environment_id":"01920000-0000-7000-8000-00000000e001","project_id":"01920000-0000-7000-8000-000000001001""#;

fn reply(rest: &str) -> ProjectAgentToolsReply {
    serde_json::from_str(&format!("{{{IDS},{rest}}}")).expect("reply decodes")
}

#[test]
fn saving_the_switch_keeps_the_other_two() {
    let body = with_own_mcp(
        reply(r#""enabled":true,"show":false,"own_mcp":false"#),
        true,
    );

    assert!(body.enabled);
    assert!(!body.show);
    assert!(body.own_mcp);
}

#[test]
fn an_older_server_reply_without_the_field_reads_as_off() {
    let old = reply(r#""enabled":true"#);

    assert!(!old.own_mcp);
    assert!(!with_own_mcp(old, false).own_mcp);
}

#[tokio::test]
async fn a_demo_server_hands_back_what_was_set() {
    let session = demo().await;

    assert!(!session.own_mcp("chat", None).await.unwrap());
    assert!(session.set_own_mcp("chat", true, None).await.unwrap());
    assert!(session.own_mcp("chat", None).await.unwrap());
}
