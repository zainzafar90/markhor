use markhor_contract::adapter::TurnRequest;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::project::ReferenceDir;

use crate::fake_claude::{FakeClaude, collect, fake, fast_timeouts};

async fn args(fake: &FakeClaude, request: TurnRequest) -> Vec<String> {
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    fake.logged("args").lines().map(str::to_owned).collect()
}

fn settings(args: &[String]) -> Option<&str> {
    let at = args.iter().position(|arg| arg == "--settings")?;

    args.get(at + 1).map(String::as_str)
}

/* the session flag changes per turn by design */
fn without_session(args: &[String]) -> Vec<String> {
    let at = args
        .iter()
        .position(|arg| arg == "--session-id" || arg == "--resume")
        .unwrap();

    [&args[..at], &args[at + 2..]].concat()
}

fn request(fake: &FakeClaude, resume: bool, subagents: Subagents) -> TurnRequest {
    TurnRequest {
        subagents,
        ..fake.request(resume, Some("opus"))
    }
}

#[tokio::test]
async fn off_denies_the_agent_tool_and_on_adds_nothing() {
    let fake = fake("replay", "text-turn.jsonl");
    let off = args(&fake, request(&fake, false, Subagents::Off)).await;
    let on = args(&fake, request(&fake, false, Subagents::On)).await;

    assert_eq!(
        settings(&off),
        Some(r#"{"permissions":{"deny":["Agent","Task"]}}"#)
    );
    assert_eq!(settings(&on), None);
    assert_eq!(off.len(), on.len() + 2);
}

#[tokio::test]
async fn off_merges_into_the_reference_rules() {
    let fake = fake("replay", "text-turn.jsonl");
    let dir = fake.cwd.join("../refs");

    std::fs::create_dir_all(&dir).unwrap();

    let root = dir.canonicalize().unwrap().display().to_string();
    let mut turn = request(&fake, false, Subagents::Off);

    turn.references.push(ReferenceDir {
        path: dir.display().to_string(),
        hint: None,
    });

    let expected = format!(r#"{{"permissions":{{"deny":["Edit(/{root}/**)","Agent","Task"]}}}}"#);

    assert_eq!(settings(&args(&fake, turn).await), Some(expected.as_str()));
}

#[tokio::test]
async fn every_turn_of_a_chat_sends_the_same_settings() {
    for subagents in [Subagents::On, Subagents::Off] {
        let fake = fake("replay", "text-turn.jsonl");
        let first = request(&fake, false, subagents);
        let mut later = request(&fake, true, subagents);

        later.native_session_id = first.native_session_id.clone();

        let first = args(&fake, first).await;
        let later = args(&fake, later).await;

        assert_eq!(settings(&first), settings(&later), "{subagents:?}");
        assert_eq!(without_session(&first), without_session(&later));
    }
}
