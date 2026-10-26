#![allow(clippy::unwrap_used)]

use super::*;

const OFF: &str = r#"{"device_id":"d1","name":"phone","created_at_unix":7,"token_sha256":"ab"}"#;
const ON: &str =
    r#"{"device_id":"d1","name":"phone","created_at_unix":7,"token_sha256":"ab","terminal":true}"#;

#[test]
fn an_old_record_reads_and_writes_the_same_bytes() {
    for text in [OFF, ON] {
        let device: Device = serde_json::from_str(text).unwrap();

        assert_eq!(serde_json::to_string(&device).unwrap(), text);
    }
}

#[test]
fn the_legacy_terminal_key_is_the_terminal_capability() {
    let off: Device = serde_json::from_str(OFF).unwrap();
    let on: Device = serde_json::from_str(ON).unwrap();

    assert!(!off.capabilities.has(Capability::Terminal));
    assert!(on.capabilities.has(Capability::Terminal));
}

#[test]
fn an_unknown_key_is_still_refused() {
    let text = OFF.replace('}', r#","capabilities":[]}"#);

    assert!(serde_json::from_str::<Device>(&text).is_err());
}
