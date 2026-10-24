use crate::fake_claude::{FakeClaude, collect, fake, fast_timeouts};
use zenro_contract::adapter::TurnRequest;

const BASE_ARGS: [&str; 11] = [
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
    "--include-partial-messages",
    "--permission-mode",
    "default",
    "--permission-prompt-tool",
    "stdio",
];

async fn run(fake: &FakeClaude, request: TurnRequest) -> Vec<String> {
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    fake.logged("args").lines().map(str::to_owned).collect()
}

fn expected(tail: &[&str]) -> Vec<String> {
    BASE_ARGS
        .iter()
        .chain(tail)
        .map(|arg| (*arg).to_owned())
        .collect()
}

#[tokio::test]
async fn first_turn_passes_session_id() {
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(false, None);
    let session = request.native_session_id.0.clone();

    let args = run(&fake, request).await;

    assert_eq!(args, expected(&["--session-id", &session]));
}

#[tokio::test]
async fn resumed_turn_passes_resume() {
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(true, None);
    let session = request.native_session_id.0.clone();

    let args = run(&fake, request).await;

    assert_eq!(args, expected(&["--resume", &session]));
}

#[tokio::test]
async fn model_is_passed_when_given() {
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(false, Some("claude-sonnet-4-5"));
    let session = request.native_session_id.0.clone();

    let args = run(&fake, request).await;

    assert_eq!(
        args,
        expected(&["--session-id", &session, "--model", "claude-sonnet-4-5"])
    );
}

#[tokio::test]
async fn turn_runs_in_cwd_and_writes_one_user_frame() {
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(false, None);

    run(&fake, request).await;

    let cwd = fake.logged("cwd");
    let stdin = fake.logged("stdin");
    let frame: serde_json::Value = serde_json::from_str(stdin.trim()).unwrap();

    assert_eq!(
        cwd.trim(),
        fake.cwd.canonicalize().unwrap().display().to_string()
    );
    assert_eq!(stdin.lines().count(), 1);
    assert_eq!(frame["type"], "user");
    assert_eq!(frame["message"]["role"], "user");
    assert_eq!(frame["message"]["content"], "Say hello");
}
