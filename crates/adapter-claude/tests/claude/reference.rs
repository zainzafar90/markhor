use markhor_contract::adapter::{Adapter, AdapterError, AdapterEvent};
use markhor_contract::project::ReferenceDir;

use crate::approval::{completed, controls, deny, tool_result};
use crate::fake_claude::{collect, ended, fake, fast_timeouts};

fn asked(events: &[AdapterEvent]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, AdapterEvent::ApprovalRequested { .. }))
}

#[tokio::test]
async fn a_write_into_a_reference_is_denied_without_asking() {
    let fake = fake("approve", "approval-write-reference.jsonl");
    let refs = fake.cwd.join("../refs");
    let mut request = fake.request(false, None);

    std::fs::create_dir(&refs).unwrap();
    request.references.push(ReferenceDir {
        path: refs.display().to_string(),
        hint: None,
    });

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let message = format!(
        "Denied in Markhor: ../refs/notes.md is inside the read-only reference folder {}",
        refs.canonicalize().unwrap().display()
    );

    assert!(!asked(&events), "{events:?}");
    assert!(events.contains(&tool_result(true, "denied")), "{events:?}");
    assert_eq!(*ended(&events), completed());
    assert_eq!(controls(&fake), [deny("req-1", &message)]);
}

#[tokio::test]
async fn the_same_write_without_references_still_asks() {
    let fake = fake("approve-wait", "approval-write-reference.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    let mut events = Vec::new();

    while !asked(&events) {
        match crate::fake_claude::next_event(&mut handle).await {
            Some(event) => events.push(event),
            None => panic!("turn ended before asking: {events:?}"),
        }
    }

    handle.request_interrupt();
    collect(&mut handle).await;
}

#[tokio::test]
async fn a_missing_reference_folder_fails_the_turn_up_front() {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(false, None);

    request.references.push(ReferenceDir {
        path: fake.cwd.join("../gone").display().to_string(),
        hint: None,
    });

    let result = fake.adapter(fast_timeouts()).start_turn(request);

    assert!(
        matches!(result, Err(AdapterError::InvalidRequest(ref reason)) if reason.contains("gone")),
        "{:?}",
        result.err()
    );
}
