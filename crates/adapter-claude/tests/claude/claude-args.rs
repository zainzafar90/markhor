use crate::fake_claude::{FakeClaude, collect, fake, fast_timeouts};
use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::PermissionMode;
use markhor_contract::project::ReferenceDir;

const BASE_ARGS: [&str; 13] = [
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
    "--include-partial-messages",
    "--thinking-display",
    "summarized",
    "--permission-mode",
    "default",
    "--permission-prompt-tool",
    "stdio",
];

pub async fn run(fake: &FakeClaude, request: TurnRequest) -> Vec<String> {
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    fake.logged("args").lines().map(str::to_owned).collect()
}

pub fn expected(tail: &[&str]) -> Vec<String> {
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
    let request = fake.request(true, Some("opus"));
    let session = request.native_session_id.0.clone();

    let args = run(&fake, request).await;

    assert_eq!(args, expected(&["--resume", &session, "--model", "opus"]));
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
async fn chat_controls_replace_the_default_permission_mode() {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(false, None);
    let session = request.native_session_id.0.clone();

    request.controls.permission_mode = PermissionMode::FullAccess;
    request.controls.effort = Some("high".to_owned());

    let args = run(&fake, request).await;

    assert_eq!(
        &args[9..],
        [
            "--permission-mode",
            "bypassPermissions",
            "--allow-dangerously-skip-permissions",
            "--effort",
            "high",
            "--permission-prompt-tool",
            "stdio",
            "--session-id",
            &session,
        ]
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
