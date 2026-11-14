use super::*;

async fn run(args: Value) -> McpResult<Value> {
    next_step(args).await.map(|output| output.value)
}

fn refusal(result: McpResult<Value>) -> String {
    result.unwrap_err().reason().to_owned()
}

#[tokio::test]
async fn a_recap_alone_comes_back_trimmed() {
    let value = run(json!({ "recap": "  Fixed the login bug.  " }))
        .await
        .unwrap();

    assert_eq!(value, json!({ "recap": "Fixed the login bug." }));
}

#[tokio::test]
async fn a_question_with_two_replies_comes_back_trimmed_in_order() {
    let value = run(json!({
        "recap": "Done.",
        "question": " Open a PR? ",
        "replies": [" Yes ", "Not yet"]
    }))
    .await
    .unwrap();

    assert_eq!(
        value,
        json!({ "recap": "Done.", "question": "Open a PR?", "replies": ["Yes", "Not yet"] })
    );
}

#[tokio::test]
async fn replies_without_a_question_are_refused() {
    let none = run(json!({ "recap": "Done.", "replies": ["Yes"] })).await;
    let blank = run(json!({ "recap": "Done.", "question": "  ", "replies": ["Yes"] })).await;

    assert_eq!(refusal(none), "replies need a question");
    assert_eq!(refusal(blank), "replies need a question");
}

#[tokio::test]
async fn more_than_two_replies_are_refused() {
    let result = run(json!({
        "recap": "Done.",
        "question": "Next?",
        "replies": ["a", "b", "c"]
    }))
    .await;

    assert_eq!(refusal(result), "replies is at most 2");
}

#[tokio::test]
async fn limits_count_characters_after_trimming_and_over_is_refused_not_cut() {
    let exact = format!("  {}  ", "é".repeat(300));
    let over = "x".repeat(301);

    assert!(run(json!({ "recap": exact })).await.is_ok());
    assert_eq!(
        refusal(run(json!({ "recap": over })).await),
        "recap is over 300 characters"
    );
    assert_eq!(
        refusal(run(json!({ "recap": "ok", "question": "q".repeat(101) })).await),
        "question is over 100 characters"
    );
    assert_eq!(
        refusal(run(json!({ "recap": "ok", "question": "q", "replies": ["r".repeat(25)] })).await),
        "a reply is over 24 characters"
    );
}

#[tokio::test]
async fn an_empty_recap_or_reply_and_unknown_fields_are_refused() {
    assert_eq!(
        refusal(run(json!({ "recap": "   " })).await),
        "recap is empty"
    );
    assert_eq!(
        refusal(run(json!({ "recap": "ok", "question": "q", "replies": [" "] })).await),
        "a reply is empty"
    );
    assert!(refusal(run(json!({ "recap": "ok", "color": "red" })).await).contains("unknown field"));
    assert!(refusal(run(json!({})).await).contains("missing field"));
}
