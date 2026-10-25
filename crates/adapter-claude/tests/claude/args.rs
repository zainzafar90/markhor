use crate::fake_claude::{FakeClaude, collect, fake, fast_timeouts};
use zenro_contract::adapter::TurnRequest;
use zenro_contract::project::ReferenceDir;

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

/* ANTHROPIC_MODEL already beats Claude's transcript restore */
fn default_resume_model() -> Vec<&'static str> {
    match std::env::var_os("ANTHROPIC_MODEL") {
        Some(value) if !value.is_empty() => Vec::new(),
        _ => vec!["--model", "default"],
    }
}

#[tokio::test]
async fn resumed_turn_passes_resume() {
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(true, Some("opus"));
    let session = request.native_session_id.0.clone();

    let args = run(&fake, request).await;

    assert_eq!(args, expected(&["--resume", &session, "--model", "opus"]));
}

#[tokio::test]
async fn explicit_then_default_resumes_on_claudes_default_not_the_transcript_model() {
    let fake = fake("replay", "text-turn.jsonl");
    let first = fake.request(false, Some("opus"));
    let session = first.native_session_id.0.clone();
    let first_args = run(&fake, first).await;
    let mut resumed = fake.request(true, None);

    resumed.native_session_id.0 = session.clone();

    let resumed_args = run(&fake, resumed).await;
    let mut tail = vec!["--resume", session.as_str()];

    tail.extend(default_resume_model());
    assert_eq!(
        first_args,
        expected(&["--session-id", &session, "--model", "opus"])
    );
    assert_eq!(resumed_args, expected(&tail));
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

fn with_references(fake: &FakeClaude, names: &[&str]) -> (TurnRequest, Vec<String>) {
    let mut request = fake.request(false, None);
    let mut roots = Vec::new();

    for name in names {
        let dir = fake.cwd.join("..").join(name);

        std::fs::create_dir_all(&dir).unwrap();

        roots.push(dir.canonicalize().unwrap().display().to_string());
        request.references.push(ReferenceDir {
            path: format!("{}/", dir.display()),
            hint: Some("patterns live here".into()),
        });
    }

    (request, roots)
}

#[tokio::test]
async fn one_reference_is_added_with_edits_denied() {
    let fake = fake("replay", "text-turn.jsonl");
    let (request, roots) = with_references(&fake, &["refs"]);
    let session = request.native_session_id.0.clone();
    let settings = format!(r#"{{"permissions":{{"deny":["Edit(/{}/**)"]}}}}"#, roots[0]);

    let args = run(&fake, request).await;

    assert_eq!(
        args,
        expected(&[
            "--session-id",
            &session,
            "--add-dir",
            &roots[0],
            "--settings",
            &settings,
        ])
    );
}

#[tokio::test]
async fn two_references_each_get_a_dir_and_a_deny_rule() {
    let fake = fake("replay", "text-turn.jsonl");
    let (request, roots) = with_references(&fake, &["refs", "docs"]);
    let session = request.native_session_id.0.clone();
    let settings = format!(
        r#"{{"permissions":{{"deny":["Edit(/{}/**)","Edit(/{}/**)"]}}}}"#,
        roots[0], roots[1]
    );

    let args = run(&fake, request).await;

    assert_eq!(
        args,
        expected(&[
            "--session-id",
            &session,
            "--add-dir",
            &roots[0],
            "--add-dir",
            &roots[1],
            "--settings",
            &settings,
        ])
    );
}
