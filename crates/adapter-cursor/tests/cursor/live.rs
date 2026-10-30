/* recordings from cursor-agent 2026.10.22-27dcf5f, paths scrubbed */
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::agent_controls::PlanMode;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::usage::UsageCompleteness;

use crate::fake_cursor::{collect, ended, fake, fast_timeouts};

const COMPLETED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Completed,
    error: None,
};

fn usage_run(events: &[AdapterEvent]) -> Option<(u64, Option<u64>, u64)> {
    events.iter().find_map(|event| match event {
        AdapterEvent::Usage(usage) => usage.run.map(|run| {
            (
                run.uncached_input_tokens,
                run.cache_read_tokens,
                run.output_tokens,
            )
        }),
        _ => None,
    })
}

#[tokio::test]
async fn a_first_turn_shows_thinking_text_and_token_usage() {
    let fake = fake("turn", "live-first.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let thinking: String = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::ReasoningDelta(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(
        thinking,
        "The user wants me to reply with exactly \"first.\""
    );
    assert!(events.contains(&AdapterEvent::TextDelta("first.".into())));
    assert_eq!(usage_run(&events), Some((11484, Some(3968), 38)));
    assert_eq!(*ended(&events), COMPLETED);

    let Some(AdapterEvent::Usage(usage)) =
        events.iter().find(|e| matches!(e, AdapterEvent::Usage(_)))
    else {
        panic!("usage expected");
    };

    assert_eq!(usage.completeness, UsageCompleteness::ChildrenUnknown);
    assert_eq!(usage.run.and_then(|run| run.reported_cost_usd), None);
    assert_eq!(usage.models[0].model, "Auto");
}

#[tokio::test]
async fn a_resumed_turn_keeps_its_chat_and_counts_only_its_own_tokens() {
    let fake = fake("turn", "live-resume.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(true, None));
    let events = collect(&mut handle).await;

    assert!(fake.args().iter().any(|arg| arg.starts_with("--resume=")));
    assert!(events.contains(&AdapterEvent::SessionStarted {
        native_session_id: NativeSessionId("bf1ba7d4-cf9f-4c06-99a7-8239a3d9fc3f".into()),
        model: "Auto".into(),
    }));
    assert_eq!(usage_run(&events), Some((182, Some(15360), 13)));
}

/* the real CLI exits 0 and reuses the unknown id: no signal of loss */
#[tokio::test]
async fn an_unknown_resume_looks_like_any_other_completed_turn() {
    let fake = fake("turn", "live-unknown-resume.jsonl");
    let mut request = fake.request(true, None);

    request.native_session_id = NativeSessionId("00000000-0000-4000-8000-000000000000".into());

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    assert!(events.contains(&AdapterEvent::SessionStarted {
        native_session_id: NativeSessionId("00000000-0000-4000-8000-000000000000".into()),
        model: "Auto".into(),
    }));
    assert_eq!(*ended(&events), COMPLETED);
    assert!(!events.iter().any(|e| matches!(e, AdapterEvent::Notice(_))));
}

#[tokio::test]
async fn plan_mode_runs_read_only_and_shows_the_plan_text() {
    let fake = fake("turn", "live-plan.jsonl");
    let mut request = fake.request(false, None);

    request.controls.plan = PlanMode::On;

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let args = fake.args();

    assert!(args.windows(2).any(|pair| pair == ["--mode", "plan"]));
    assert!(!args.contains(&"--force".to_owned()));
    assert!(events.iter().any(|event| matches!(
        event,
        AdapterEvent::ToolCall { name, .. } if name == "createPlan"
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        AdapterEvent::TextDelta(text) if text.contains("plan-made.txt")
    )));
    assert_eq!(*ended(&events), COMPLETED);
}

#[tokio::test]
async fn a_real_shell_call_shows_only_its_command_and_its_output() {
    let fake = fake("turn", "live-shell.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let call = events.iter().find_map(|event| match event {
        AdapterEvent::ToolCall { name, input, .. } => Some((name.as_str(), input.as_str())),
        _ => None,
    });

    assert_eq!(
        call,
        Some((
            "bash",
            r#"{"command":"echo hi > /work/outside/escaped.txt ; echo \"exit1=$?\" ; echo hi > inside.txt ; echo \"exit2=$?\""}"#
        ))
    );
    assert!(events.iter().any(|event| matches!(
        event,
        AdapterEvent::ToolResult { is_error: false, output, .. } if output == "exit1=0\nexit2=0\n"
    )));
}
