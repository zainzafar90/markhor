#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn a_request_with_an_id_is_answered() {
    let body = br#"{"jsonrpc":"2.0","id":7,"method":"tools/list"}"#;

    assert_eq!(
        parse(body).unwrap(),
        Incoming::Request {
            id: json!(7),
            method: "tools/list".to_owned(),
            params: json!({}),
        }
    );
}

#[test]
fn a_message_without_an_id_is_a_notification_that_gets_no_reply() {
    let body = br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;

    assert_eq!(
        parse(body).unwrap(),
        Incoming::Notification {
            method: "notifications/initialized".to_owned()
        }
    );
}

#[test]
fn a_batch_is_refused_because_the_current_spec_has_none() {
    let refused = parse(br#"[{"jsonrpc":"2.0","id":1,"method":"ping"}]"#).unwrap_err();

    assert_eq!(refused["error"]["code"], INVALID_REQUEST);
}

#[test]
fn text_that_is_not_json_gets_a_parse_error() {
    let refused = parse(b"not json").unwrap_err();

    assert_eq!(refused["error"]["code"], PARSE_ERROR);
}

#[test]
fn another_protocol_version_of_jsonrpc_is_refused_with_the_callers_id() {
    let refused = parse(br#"{"jsonrpc":"1.0","id":9,"method":"ping"}"#).unwrap_err();

    assert_eq!(refused["error"]["code"], INVALID_REQUEST);
    assert_eq!(refused["id"], json!(9));
}

#[test]
fn a_tool_failure_is_marked_as_an_error_inside_the_result() {
    let reply = tool_result("no".to_owned(), true);

    assert_eq!(reply["isError"], json!(true));
    assert_eq!(reply["content"][0]["text"], json!("no"));
}
