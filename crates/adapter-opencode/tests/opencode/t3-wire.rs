/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/testkit/fixtures/{opencode2_interrupt,opencode2_resume_after_restart}/opencode_transcript.ndjson */
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::ids::NativeSessionId;

use crate::fake_opencode::{collect, ended, fake, fast_timeouts, text_of, wait_for_text};

#[tokio::test]
async fn a_real_interrupt_ends_interrupted_and_the_aborted_tool_is_an_error() {
    let fake = fake("../t3/interrupt-real");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_text(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;
    let aborted = events.iter().any(|event| {
        matches!(
            event,
            AdapterEvent::ToolResult { is_error: true, output, .. }
                if output == "Tool execution interrupted"
        )
    });

    assert!(aborted, "{events:?}");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
}

#[tokio::test]
async fn a_real_resumed_turn_streams_reasoning_then_text_and_completes() {
    let fake = fake("../t3/resume-after-restart");
    let request = TurnRequest {
        resume: true,
        native_session_id: NativeSessionId("ses_fake1".into()),
        ..fake.request()
    };
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    let reasoned = events
        .iter()
        .any(|event| matches!(event, AdapterEvent::ReasoningDelta(_)));

    assert!(reasoned, "{events:?}");
    assert_eq!(
        text_of(&events),
        "You asked me to run `sleep 25 && echo LATE2` in the foreground, but the shell execution was interrupted before it completed."
    );
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
