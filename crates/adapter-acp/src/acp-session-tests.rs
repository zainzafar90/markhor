use crate::acp_wire::RpcError;

use super::*;

fn caps(load_session: bool, resume: bool) -> AgentCaps {
    AgentCaps {
        load_session,
        resume,
        ..AgentCaps::default()
    }
}

fn rpc(code: i64, message: &str) -> CallError {
    CallError::Rpc(RpcError {
        code,
        message: message.to_owned(),
    })
}

#[test]
fn resume_is_preferred_then_load_and_an_agent_with_neither_has_no_method() {
    assert_eq!(restore_method(&caps(true, true)), Some("session/resume"));
    assert_eq!(restore_method(&caps(true, false)), Some("session/load"));
    assert_eq!(restore_method(&caps(false, true)), Some("session/resume"));
    assert_eq!(restore_method(&caps(false, false)), None);
}

#[test]
fn only_a_missing_session_starts_a_fresh_one() {
    assert!(session_unrestorable(&rpc(-32002, "")));
    assert!(session_unrestorable(&rpc(-32601, "")));
    assert!(session_unrestorable(&rpc(-1, "Session not found: abc")));
}

#[test]
fn a_bare_not_found_a_timeout_or_a_crash_keeps_the_session_for_the_next_try() {
    assert!(!session_unrestorable(&rpc(
        -1,
        "MCP server command not found"
    )));
    assert!(!session_unrestorable(&CallError::TimedOut));
    assert!(!session_unrestorable(&CallError::Closed(None)));
}

#[test]
fn models_come_from_the_session_reply_and_are_empty_when_it_has_none() {
    let reply = json!({
        "sessionId": "s",
        "models": {
            "currentModelId": "fast",
            "availableModels": [{ "modelId": "fast", "name": "Fast" }, { "modelId": "deep" }],
        },
    });

    assert_eq!(
        parse_models(&reply),
        (
            Some("fast".to_owned()),
            vec!["fast".to_owned(), "deep".to_owned()]
        )
    );
    assert_eq!(
        parse_models(&json!({ "sessionId": "s" })),
        (None, Vec::new())
    );
}

#[test]
fn failures_name_the_call_and_the_agents_own_words() {
    assert_eq!(
        describe("session/new", &rpc(-32603, "boom")),
        "session/new failed: boom (code -32603)"
    );
    assert!(describe("initialize", &CallError::TimedOut).contains("timed out"));
}

#[test]
fn a_secret_in_an_agent_error_is_redacted_and_a_long_one_is_cut() {
    let leaked = describe("session/new", &rpc(-1, "bad api_key=sk-live-1234 for user"));
    let long = describe("session/new", &rpc(-1, &"x".repeat(5000)));

    assert!(!leaked.contains("sk-live-1234"), "{leaked}");
    assert!(long.len() < 400, "{}", long.len());
    assert!(long.ends_with('…'), "{long}");
}
