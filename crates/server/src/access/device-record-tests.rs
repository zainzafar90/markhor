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
fn the_hub_key_is_the_hub_capability_and_stays_off_when_absent() {
    let text = ON.replace('}', r#","hub":true}"#);
    let hub: Device = serde_json::from_str(&text).unwrap();
    let plain: Device = serde_json::from_str(ON).unwrap();

    assert!(hub.capabilities.has(Capability::Hub));
    assert!(!plain.capabilities.has(Capability::Hub));
    assert_eq!(serde_json::to_string(&hub).unwrap(), text);
}

#[test]
fn an_unknown_key_is_still_refused() {
    let text = OFF.replace('}', r#","capabilities":[]}"#);

    assert!(serde_json::from_str::<Device>(&text).is_err());
}
