use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision};
use serde_json::json;

use crate::fake_codex::{collect, fake, fast_timeouts, next_event};
use crate::steer::steer;

/* select order is random: try several turns */
const TRIES: usize = 12;

#[tokio::test]
async fn a_declined_approval_reaches_codex_before_the_steer_that_declined_it() {
    for _ in 0..TRIES {
        let fake = fake("turn", "approval-steer.jsonl");
        let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

        while !matches!(
            next_event(&mut handle).await,
            Some(AdapterEvent::ApprovalRequested { .. })
        ) {}

        let deny = ApprovalDecision {
            native_id: "100".into(),
            answer: ApprovalAnswer::Deny,
        };

        handle.decisions.try_send(deny).unwrap();
        handle.steers.try_send(steer("do something else")).unwrap();
        collect(&mut handle).await;

        let sent = fake.sent();
        let decline = json!({ "id": 100, "result": { "decision": "decline" } });
        let declined_at = sent.iter().position(|line| *line == decline);
        let steered_at = sent.iter().position(|line| line["method"] == "turn/steer");

        /* a turn that ends first never sends it */
        let in_order = steered_at.is_none_or(|steered| Some(steered) > declined_at);

        assert!(declined_at.is_some() && in_order, "{sent:?}");
    }
}
