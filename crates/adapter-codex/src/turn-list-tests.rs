/* page shape from T3 Code (MIT): thread_rollback/codex_transcript.ndjson */
use serde_json::{Value, json};

use super::{list_params, read_page};

fn recorded_page(client_id: Value) -> Value {
    json!({
        "data": [{
            "id": "01a0d5ef-ac4e-7471-a4a8-6776e39e6d29",
            "items": [
                {
                    "type": "userMessage",
                    "id": "01a0d5ef-ad0e-78d0-af5c-7145f750bd81",
                    "clientId": client_id,
                    "content": [{ "type": "text", "text": "second turn", "text_elements": [] }]
                },
                { "type": "agentMessage", "id": "msg_1", "text": "done", "phase": "final_answer" }
            ],
            "itemsView": "summary",
            "status": "completed",
            "error": null
        }],
        "nextCursor": "{\"rolloutOrdinal\":16}",
        "backwardsCursor": "{\"rolloutOrdinal\":16,\"includeAnchor\":true}"
    })
}

#[test]
fn a_page_request_names_newest_first_and_summary_items() {
    let params = list_params("thread-1", Some("c1"));

    assert_eq!(params["threadId"], "thread-1");
    assert_eq!(params["cursor"], "c1");
    assert_eq!(params["sortDirection"], "desc");
    assert_eq!(params["itemsView"], "summary");
    assert_eq!(params["limit"], 100);
}

#[test]
fn the_first_page_request_sends_a_null_cursor() {
    assert!(list_params("thread-1", None)["cursor"].is_null());
}

#[test]
fn a_recorded_page_reads_its_turns_and_next_cursor() {
    let page = read_page(&recorded_page(Value::Null), "run-1").unwrap();

    assert_eq!(
        page.turns,
        [("01a0d5ef-ac4e-7471-a4a8-6776e39e6d29".into(), false)]
    );
    assert_eq!(page.next.as_deref(), Some("{\"rolloutOrdinal\":16}"));
}

#[test]
fn a_user_message_carrying_the_run_id_marks_the_turn_ours() {
    let page = read_page(&recorded_page(json!("run-1")), "run-1").unwrap();

    assert!(page.turns[0].1);
}

#[test]
fn a_reply_without_data_is_an_error() {
    assert!(read_page(&json!({ "nextCursor": null }), "run-1").is_err());
}
