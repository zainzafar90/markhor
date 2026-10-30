use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use serde_json::json;

use crate::fake_acp::{FakeAcp, ended, run_to_end, start};

#[tokio::test]
async fn exceeding_the_tool_budget_stops_the_turn_as_unknown() {
    let updates: Vec<_> = (0..4097)
        .map(|index| {
            json!({ "update": {
        "sessionUpdate": "tool_call", "toolCallId": format!("t-{index}"),
        "kind": "execute", "status": "completed",
    } })
        })
        .collect();
    let fake = FakeAcp::new(json!({ "prompt": updates }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Unknown);
    assert!(ended(&events).1.unwrap().contains("tool tracking budget"));
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, AdapterEvent::ToolCall { .. }))
            .count(),
        4096
    );
}
