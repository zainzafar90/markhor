use serde_json::json;

use super::*;

fn update(kind: &str, extra: serde_json::Value) -> Incoming {
    let mut body = json!({ "sessionUpdate": kind });

    for (key, value) in extra.as_object().cloned().unwrap_or_default() {
        body[key] = value;
    }

    Incoming::Notification {
        method: "session/update".to_owned(),
        params: json!({ "sessionId": "s", "update": body }),
    }
}

#[test]
fn setup_mode_updates_are_consumed_once_and_never_replayed_to_the_prompt() {
    let mut watch = Watch::default();

    watch.read_ahead(update(
        "current_mode_update",
        json!({ "currentModeId": "dont_ask" }),
    ));
    watch.read_ahead(update("agent_message_chunk", json!({})));
    watch.read_ahead(update(
        "current_mode_update",
        json!({ "currentModeId": "default" }),
    ));

    assert_eq!(watch.take_mode().as_deref(), Some("default"));
    assert!(matches!(
        watch.next_ahead(),
        Some(Incoming::Notification { .. })
    ));
    assert!(watch.next_ahead().is_none(), "no mode update is queued");
}
