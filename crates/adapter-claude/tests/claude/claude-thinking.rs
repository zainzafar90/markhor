/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts */
use crate::args::run;
use crate::fake_claude::fake;

const FLAG: [&str; 2] = ["--thinking-display", "summarized"];

#[tokio::test]
async fn a_turn_asks_for_summarized_thinking() {
    let fake = fake("replay", "text-turn.jsonl");
    let args = run(&fake, fake.request(false, None)).await;

    assert!(args.windows(2).any(|pair| pair == FLAG));
}

#[tokio::test]
async fn settings_that_turn_thinking_off_leave_the_flag_out() {
    let fake = fake("replay", "text-turn.jsonl");

    std::fs::write(
        fake.config.join("settings.json"),
        r#"{"alwaysThinkingEnabled":false}"#,
    )
    .unwrap();

    let args = run(&fake, fake.request(false, None)).await;

    assert!(!args.iter().any(|arg| arg == "--thinking-display"));
}
