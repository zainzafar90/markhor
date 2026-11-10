#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{NativeSessionId, RunId};

#[tokio::test]
async fn a_stream_directive_holds_its_token_rate() {
    let adapter = FakeAdapter::new(Barriers::new());

    let request = TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: markhor_contract::ids::ConversationId::new_v7(),
        keep_warm: false,
        cut: None,
        spawn: Default::default(),
        cwd: "/tmp".to_owned(),
        text: "bench [fake:stream=1@50]".to_owned(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId("fake".to_owned()),
        resume: false,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
    };

    let started = Instant::now();
    let mut handle = adapter.start_turn(request).unwrap();
    let mut deltas = 0;
    let mut ended = None;

    while let Some(event) = handle.events.recv().await {
        match event {
            AdapterEvent::TextDelta(_) => deltas += 1,
            AdapterEvent::Ended { status, .. } => ended = Some(status),
            _ => {}
        }
    }

    let elapsed = started.elapsed();

    assert_eq!(deltas, 50);
    assert_eq!(ended, Some(TurnEndStatus::Completed));
    assert!(elapsed >= Duration::from_millis(950), "{elapsed:?}");
    assert!(elapsed <= Duration::from_millis(1_500), "{elapsed:?}");
}
