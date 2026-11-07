use serde_json::json;

use markhor_contract::mcp_server_state::{McpConnection, McpServerState};

use super::{authorization_url, checked_name, login_params, resume_params, states_of};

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
