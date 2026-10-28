use serde_json::json;

use super::*;

#[test]
fn a_message_with_method_and_id_is_a_request_the_agent_expects_answered() {
    let parsed = parse_line(
        r#"{"jsonrpc":"2.0","id":7,"method":"fs/read_text_file","params":{"path":"/x"}}"#,
    );

    assert_eq!(
        parsed,
        Ok(Incoming::Request {
            id: json!(7),
            method: "fs/read_text_file".to_owned(),
            params: json!({"path": "/x"}),
        })
    );
}

#[test]
fn a_message_with_a_method_and_no_id_is_a_notification() {
    let parsed = parse_line(r#"{"jsonrpc":"2.0","method":"session/update","params":{}}"#);

    assert!(matches!(parsed, Ok(Incoming::Notification { .. })));
}

#[test]
fn an_error_response_keeps_its_code_so_auth_required_can_be_told_apart() {
    let parsed = parse_line(
        r#"{"jsonrpc":"2.0","id":2,"error":{"code":-32000,"message":"Authentication required"}}"#,
    );

    assert_eq!(
        parsed,
        Ok(Incoming::Response {
            id: 2,
            result: Err(RpcError {
                code: AUTH_REQUIRED,
                message: "Authentication required".to_owned()
            }),
        })
    );
}

#[test]
fn output_that_is_not_json_rpc_is_reported_not_guessed_at() {
    assert_eq!(parse_line("starting up..."), Err(WireError::NotJson));
    assert!(matches!(parse_line("{}"), Err(WireError::NotRpc(_))));
    assert!(matches!(
        parse_line(r#"{"id":"abc","result":{}}"#),
        Err(WireError::NotRpc(_))
    ));
    assert!(matches!(
        parse_line(r#"{"id":1}"#),
        Err(WireError::NotRpc(_))
    ));
}

#[test]
fn a_reply_to_an_agent_request_echoes_its_id_unchanged() {
    let line = error_line(&json!("req-9"), METHOD_NOT_FOUND, "no");
    let back: serde_json::Value = serde_json::from_str(&line).unwrap_or_default();

    assert_eq!(back["id"], "req-9");
    assert_eq!(back["error"]["code"], METHOD_NOT_FOUND);
}

#[test]
fn a_message_without_jsonrpc_2_0_is_refused_even_when_its_id_matches() {
    for line in [
        r#"{"id":1,"result":{"stopReason":"end_turn"}}"#,
        r#"{"jsonrpc":"1.0","id":1,"result":{}}"#,
        r#"{"jsonrpc":2,"id":1,"result":{}}"#,
        r#"{"method":"session/update","params":{}}"#,
    ] {
        assert!(
            matches!(parse_line(line), Err(WireError::NotRpc(_))),
            "{line}"
        );
    }
}

#[test]
fn a_request_id_must_be_a_string_or_a_number() {
    for id in ["{}", "[1]", "true"] {
        let line = format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"fs/read_text_file"}}"#);

        assert!(
            matches!(parse_line(&line), Err(WireError::NotRpc(_))),
            "{line}"
        );
    }
}
