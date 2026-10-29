use serde_json::json;

use super::agent_text;

#[test]
fn recovery_returns_every_assistant_message_when_nothing_was_shown() {
    let turn = json!({ "items": [
        { "type": "agentMessage", "text": "Looking." },
        { "type": "commandExecution", "text": "tool output" },
        { "type": "agentMessage", "text": "Hello there!" },
    ] });

    assert_eq!(agent_text(&turn, ""), Some("Looking.Hello there!".into()));
}

#[test]
fn recovery_returns_the_suffix_starting_inside_an_earlier_message() {
    let turn = json!({ "items": [
        { "type": "agentMessage", "text": "Looking." },
        { "type": "agentMessage", "text": "Hello there!" },
    ] });

    assert_eq!(agent_text(&turn, "Look"), Some("ing.Hello there!".into()));
}

#[test]
fn recovery_omits_fully_shown_messages() {
    let turn = json!({ "items": [
        { "type": "agentMessage", "text": "Looking." },
        { "type": "agentMessage", "text": "Hello there!" },
    ] });

    assert_eq!(agent_text(&turn, "Looking.Hello there!"), None);
}
