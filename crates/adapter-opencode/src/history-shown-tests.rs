use serde_json::json;

use super::*;

#[test]
fn shown_text_is_removed_before_the_reply_is_capped() {
    let prefix = "é".repeat(40_000);
    let check = HistoryCheck {
        session: "ses_test".to_owned(),
        cwd: "/tmp".to_owned(),
        prompt: "go".to_owned(),
        message_id: Some("msg_ours".to_owned()),
        since: 1000.0,
        resume: true,
        shown_text: prefix.clone(),
    };
    let messages = [
        json!({ "type": "user", "id": "msg_ours", "text": "go", "time": { "created": 1500 } }),
        json!({ "type": "assistant", "time": { "completed": 1600 },
            "content": [{ "type": "text", "text": format!("{prefix}tail") }] }),
    ];

    let result = check.judge(&messages);

    assert!(matches!(result, Reconciled::Completed { text: Some(text), .. } if text == "tail"));
}
