use super::*;

#[test]
fn unknown_types_and_bad_json_are_distinct() {
    assert!(matches!(
        parse_frame(r#"{"type":"mystery"}"#),
        Ok(Frame::Other(kind)) if kind == "mystery"
    ));

    assert!(parse_frame("not json").is_err());
}

#[test]
fn lifecycle_and_control_responses_parse_to_their_frames() {
    let lifecycle = r#"{"type":"command_lifecycle","command_uuid":"u1","state":"started"}"#;
    let reply = r#"{"type":"control_response","response":{"subtype":"error","request_id":"r","error":"no"}}"#;

    assert!(matches!(
        parse_frame(lifecycle),
        Ok(Frame::Lifecycle(frame)) if frame.command_uuid == "u1" && frame.state == "started"
    ));
    assert!(matches!(
        parse_frame(reply),
        Ok(Frame::ControlResponse(frame)) if frame.failure().as_deref() == Some("no")
    ));
}
