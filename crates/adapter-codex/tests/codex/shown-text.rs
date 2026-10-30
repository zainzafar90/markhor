use markhor_contract::adapter::Adapter;
use markhor_contract::reconcile::Reconciled;
use serde_json::json;

use crate::fake_codex::{FAKE_THREAD, fake_history, fast_timeouts};
use crate::reconcile::{history, request};

#[tokio::test]
async fn shown_text_is_removed_before_the_recovered_reply_is_capped() {
    let prefix = "é".repeat(40_000);
    let reply = format!("{prefix}tail");
    let fake = fake_history(&history(vec![json!({
        "id": "ours", "status": "completed", "startedAt": 1792843200,
        "items": [
            { "type": "userMessage", "content": [{ "type": "text", "text": "Say hello" }] },
            { "type": "agentMessage", "text": reply },
        ],
    })]));
    let mut request = request(&fake, FAKE_THREAD, true);

    request.shown_text = prefix;

    let result = fake
        .adapter(fast_timeouts())
        .reconcile(request)
        .unwrap()
        .await
        .unwrap();

    assert!(matches!(result, Reconciled::Completed { text: Some(text), .. } if text == "tail"));
}

#[tokio::test]
async fn shown_text_can_include_the_earlier_agent_message() {
    let fake = fake_history(&history(vec![json!({
        "id": "ours", "status": "completed", "startedAt": 1792843200,
        "items": [
            { "type": "userMessage", "content": [{ "type": "text", "text": "Say hello" }] },
            { "type": "agentMessage", "text": "Looking." },
            { "type": "agentMessage", "text": "Hello there!" },
        ],
    })]));
    let mut request = request(&fake, FAKE_THREAD, true);

    request.shown_text = "Looking.Hello".to_owned();

    let result = fake
        .adapter(fast_timeouts())
        .reconcile(request)
        .unwrap()
        .await
        .unwrap();

    assert!(matches!(result, Reconciled::Completed { text: Some(text), .. } if text == " there!"));
}
