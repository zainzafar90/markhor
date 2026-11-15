use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::context_window::{COMPACT_COMMAND, CompactTrigger, Compaction};

#[tokio::test]
async fn compact_goes_to_claude_as_its_own_slash_command_and_reports_the_boundary() {
    let fake = fake("replay", "compact-turn.jsonl");
    let request = TurnRequest {
        text: COMPACT_COMMAND.to_owned(),
        images: Vec::new(),
        ..fake.request(true, None)
    };

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let sent: serde_json::Value = serde_json::from_str(fake.logged("stdin").trim()).unwrap();

    assert_eq!(sent["message"]["content"], COMPACT_COMMAND);
    assert!(events.contains(&AdapterEvent::Compacting(CompactTrigger::Manual)));
    assert!(events.contains(&AdapterEvent::Compacted(Compaction {
        before_tokens: Some(182_400),
        after_tokens: Some(31_200),
    })));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::Context(_))),
        "no model call since the boundary"
    );
    assert_eq!(
        ended(&events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
