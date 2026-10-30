use super::*;

#[test]
fn the_bundled_cli_frames_parse() {
    let init = r#"{"type":"system","subtype":"init","apiKeySource":"login","cwd":"/w","session_id":"s1","model":"Claude 4 Sonnet","permissionMode":"default"}"#;
    let said = r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Hel"},{"type":"text","text":"lo"}]},"session_id":"s1"}"#;
    let done = r#"{"type":"result","subtype":"success","is_error":false,"duration_ms":5,"result":"Hello","session_id":"s1"}"#;

    assert_eq!(
        parse_frame(init),
        Some(Frame {
            session: "s1".into(),
            kind: Kind::Init {
                model: "Claude 4 Sonnet".into()
            }
        })
    );
    assert_eq!(
        parse_frame(said).map(|frame| frame.kind),
        Some(Kind::Assistant {
            text: "Hello".into()
        })
    );
    assert_eq!(
        parse_frame(done).map(|frame| frame.kind),
        Some(Kind::Result {
            is_error: false,
            text: "Hello".into(),
            usage: None
        })
    );
}

#[test]
fn a_failed_result_is_an_error_even_without_the_flag() {
    let line = r#"{"type":"result","subtype":"error","result":"boom","session_id":"s1"}"#;

    assert_eq!(
        parse_frame(line).map(|frame| frame.kind),
        Some(Kind::Result {
            is_error: true,
            text: "boom".into(),
            usage: None
        })
    );
}

#[test]
fn echoes_unknown_kinds_and_stray_text_are_not_output() {
    let echo = r#"{"type":"user","message":{"role":"user","content":[]},"session_id":"s1"}"#;
    let future = r#"{"type":"interaction_query","subtype":"request","session_id":"s1"}"#;
    let done = r#"{"type":"thinking","subtype":"completed","session_id":"s1"}"#;

    assert_eq!(
        parse_frame(echo).map(|frame| frame.kind),
        Some(Kind::Ignored)
    );
    assert_eq!(
        parse_frame(future).map(|frame| frame.kind),
        Some(Kind::Ignored)
    );
    assert_eq!(
        parse_frame(done).map(|frame| frame.kind),
        Some(Kind::Ignored)
    );
    assert_eq!(parse_frame("Update available"), None);
    assert_eq!(parse_frame("[1,2]"), None);
}

#[test]
fn a_lone_surrogate_does_not_drop_the_line() {
    let line = r#"{"type":"assistant","message":{"content":[{"type":"text","text":"a\ud800b"}]}}"#;

    assert_eq!(
        parse_frame(line).map(|frame| frame.kind),
        Some(Kind::Assistant {
            text: "a\u{fffd}b".into()
        })
    );
}

#[test]
fn a_thinking_delta_is_reasoning_text() {
    let line = r#"{"type":"thinking","subtype":"delta","text":" user wants","session_id":"s1","timestamp_ms":1}"#;

    assert_eq!(
        parse_frame(line).map(|frame| frame.kind),
        Some(Kind::Thinking {
            text: " user wants".into()
        })
    );
}
