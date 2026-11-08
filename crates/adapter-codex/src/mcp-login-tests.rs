use serde_json::json;

use markhor_contract::mcp_server_state::{McpConnection, McpServerState};

use super::{authorization_url, checked_name, login_params, resume_params, states_of};
use crate::wire::{Message, parse_message};

/* shapes from T3's generated app-server schema */
const T3_SHAPES: &str = include_str!("../tests/fixtures/t3/oauth-login.jsonl");
const T3_PARAM_FIELDS: [&str; 5] = [
    "name",
    "threadId",
    "timeoutSecs",
    "scopes",
    "clientRegistration",
];

fn frames() -> Vec<serde_json::Value> {
    T3_SHAPES
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn t3_recorded_login_shapes_match_what_we_send_and_read() {
    let frames = frames();
    let asked = login_params("linear", Some("thread-1"));

    for key in asked.as_object().unwrap().keys() {
        assert!(T3_PARAM_FIELDS.contains(&key.as_str()), "T3 has no {key}");
    }

    assert_eq!(frames[0]["params"]["threadId"], asked["threadId"]);
    assert_eq!(
        authorization_url(&frames[1]["result"]),
        Ok("https://auth.example/authorize?state=abc".to_owned())
    );

    for done in [&frames[2], &frames[3]] {
        let line = done.to_string();
        let Ok(Some(Message::Notification { method, params })) = parse_message(&line) else {
            panic!("not a notification: {line}");
        };

        assert_eq!(method, "mcpServer/oauthLogin/completed");
        assert_eq!(params["name"], "linear");
        assert!(params["success"].is_boolean());
    }

    assert_eq!(frames[6]["method"], "account/login/completed");
}

#[test]
fn the_login_reply_must_carry_a_url() {
    let reply =
        json!({ "authorizationUrl": "https://auth.example/authorize?x=1", "loginId": "l1" });

    assert_eq!(
        authorization_url(&reply),
        Ok("https://auth.example/authorize?x=1".to_owned())
    );
    assert!(authorization_url(&json!({ "loginId": "l1" })).is_err());
    assert!(authorization_url(&json!({ "authorizationUrl": "" })).is_err());
}

#[test]
fn server_names_are_bounded_and_printable() {
    assert!(checked_name("linear").is_ok());
    assert!(checked_name("").is_err());
    assert!(checked_name("a\nb").is_err());
    assert!(checked_name(&"x".repeat(201)).is_err());
}

#[test]
fn the_login_request_carries_the_chats_thread() {
    let with = login_params("linear", Some("thread-1"));

    assert_eq!(with["threadId"], "thread-1");
    assert_eq!(with["name"], "linear");
    assert!(login_params("linear", None).get("threadId").is_none());
}

#[test]
fn the_helper_resumes_that_thread_in_the_chats_folder() {
    let params = resume_params("thread-1", std::path::Path::new("/work/app"));

    assert_eq!(params["threadId"], "thread-1");
    assert_eq!(params["cwd"], "/work/app");
    assert_eq!(params["excludeTurns"], true);
}

#[test]
fn fresh_states_come_from_the_status_list() {
    let result = json!({ "data": [
        { "name": "linear", "runtimeStatus": "connected" },
        { "name": "docs", "authStatus": "notLoggedIn" },
    ] });

    assert_eq!(
        states_of(&result),
        vec![
            McpServerState {
                name: "linear".to_owned(),
                state: McpConnection::Connected
            },
            McpServerState {
                name: "docs".to_owned(),
                state: McpConnection::NeedsAuth
            },
        ]
    );
}
