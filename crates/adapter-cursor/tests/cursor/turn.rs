use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use markhor_contract::ids::NativeSessionId;

use crate::fake_cursor::{collect, ended, fake, fast_timeouts, group_gone};

const COMPLETED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Completed,
    error: None,
};

#[tokio::test]
async fn a_turn_streams_text_and_tools_then_completes() {
    let fake = fake("turn", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        events,
        [
            AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId("fake-session".into()),
                model: "Claude 4 Sonnet".into(),
            },
            AdapterEvent::TextDelta("Hel".into()),
            AdapterEvent::ToolCall {
                tool_id: "call-1".into(),
                name: "bash".into(),
                input: r#"{"command":"echo hi"}"#.into(),
            },
            AdapterEvent::ToolResult {
                tool_id: "call-1".into(),
                is_error: false,
                output: "hi\n".into(),
            },
            AdapterEvent::ToolCall {
                tool_id: "call-2".into(),
                name: "bash".into(),
                input: r#"{"command":"false"}"#.into(),
            },
            AdapterEvent::ToolResult {
                tool_id: "call-2".into(),
                is_error: true,
                output: "nope".into(),
            },
            AdapterEvent::TextDelta("lo".into()),
            COMPLETED,
        ]
    );

    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn the_first_turn_prints_forced_and_hands_over_the_prompt_on_stdin() {
    let fake = fake("turn", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, Some("gpt-5")));

    collect(&mut handle).await;

    assert_eq!(
        fake.args(),
        [
            "-p",
            "--output-format",
            "stream-json",
            "--force",
            "--model",
            "gpt-5"
        ]
    );

    assert_eq!(fake.logged("prompt"), "Say hello");

    assert_eq!(
        fake.logged("cwd").trim(),
        fake.cwd.canonicalize().unwrap().to_str().unwrap()
    );
}

#[tokio::test]
async fn a_resumed_turn_names_the_chat_it_resumes() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = fake.request(true, None);
    let chat = request.native_session_id.0.clone();
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    assert!(fake.args().contains(&format!("--resume={chat}")));
}

#[tokio::test]
async fn a_short_prompt_is_not_in_argv_either() {
    let fake = fake("turn", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    collect(&mut handle).await;

    assert!(!fake.args().iter().any(|arg| arg.contains("Say hello")));
    assert_eq!(fake.logged("stdin"), "Say hello");
}

#[tokio::test]
async fn a_large_prompt_goes_on_stdin_not_argv() {
    let fake = fake("turn", "text-turn.jsonl");
    let mut request = fake.request(false, None);

    request.text = "y".repeat(150_000);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), COMPLETED);
    assert!(!fake.args().iter().any(|arg| arg.contains("yyy")));
    assert_eq!(fake.logged("prompt").len(), 150_000);
}

#[tokio::test]
async fn a_result_with_no_streamed_text_still_shows_its_words() {
    let fake = fake("turn", "result-only.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(events.contains(&AdapterEvent::TextDelta("Final words".into())));
    assert_eq!(*ended(&events), COMPLETED);
}

#[tokio::test]
async fn the_account_folder_and_chat_marker_reach_the_agent() {
    let fake = fake("turn", "text-turn.jsonl");
    let mut request = fake.request(false, None);

    request.spawn.origin = Some("chat-7".into());
    request.spawn.config_dir = Some("/accounts/cursor-a".into());

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    assert_eq!(
        fake.logged("env").trim(),
        "config=/accounts/cursor-a origin=chat-7"
    );
}

#[test]
fn cursor_has_no_steer_fork_or_model_switch() {
    let capabilities = fake("turn", "text-turn.jsonl")
        .adapter(fast_timeouts())
        .capabilities();

    assert!(capabilities.interrupt);
    assert!(!capabilities.steer && !capabilities.fork && !capabilities.model_in_place);
}
