use markhor_contract::adapter::TurnRequest;
use markhor_contract::chat_settings::Subagents;

use crate::fake_codex::{FakeCodex, collect, fake, fast_timeouts};

const OFF: [&str; 9] = [
    "app-server",
    "-c",
    "agents.enabled=false",
    "--disable",
    "multi_agent",
    "--disable",
    "multi_agent_v2",
    "-c",
    "notify=[]",
];

async fn args(fake: &FakeCodex, request: TurnRequest) -> Vec<String> {
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    fake.logged("args").lines().map(str::to_owned).collect()
}

fn request(fake: &FakeCodex, resume: bool, subagents: Subagents) -> TurnRequest {
    TurnRequest {
        subagents,
        ..fake.request(resume, None)
    }
}

#[tokio::test]
async fn off_disables_both_multi_agent_backends_on_start_and_resume() {
    let fake = fake("turn", "text-turn.jsonl");

    for resume in [false, true] {
        assert_eq!(
            args(&fake, request(&fake, resume, Subagents::Off)).await,
            OFF,
            "resume {resume}"
        );
    }
}

#[tokio::test]
async fn on_adds_no_subagent_flags() {
    let fake = fake("turn", "text-turn.jsonl");

    for resume in [false, true] {
        assert_eq!(
            args(&fake, request(&fake, resume, Subagents::On)).await,
            ["app-server", "-c", "notify=[]"]
        );
    }
}
