use crate::rpc_error::{INVALID_REQUEST, RpcError};
use crate::wire::*;

fn parse(line: &str) -> Message {
    parse_message(line).unwrap().unwrap()
}

#[test]
fn messages_are_told_apart_by_id_and_method() {
    let request = parse(r#"{"id":7,"method":"item/fileChange/requestApproval","params":{}}"#);
    let note = parse(r#"{"method":"turn/started","params":{"turn":{"id":"t"}}}"#);
    let reply = parse(r#"{"id":3,"result":{"turn":{"id":"t"}}}"#);

    assert!(matches!(request, Message::ServerRequest { id, .. } if id == 7));
    assert!(matches!(note, Message::Notification { method, .. } if method == "turn/started"));
    assert!(matches!(
        reply,
        Message::Response {
            id: Some(3),
            outcome: Ok(_)
        }
    ));
}

#[test]
fn error_responses_carry_their_message() {
    let reply = parse(r#"{"id":2,"error":{"code":-32600,"message":"no rollout"}}"#);

    assert_eq!(
        reply,
        Message::Response {
            id: Some(2),
            outcome: Err(RpcError::new(Some(INVALID_REQUEST), "no rollout")),
        }
    );
}

#[test]
fn non_rpc_json_and_bad_json_are_distinct() {
    assert!(parse_message(r#"{"hello":1}"#).unwrap().is_none());
    assert!(parse_message("not json").is_err());
}
