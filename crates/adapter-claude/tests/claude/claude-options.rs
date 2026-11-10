use markhor_contract::chat_settings::Subagents;

use crate::args::{expected, run};
use crate::fake_claude::fake;

#[tokio::test]
async fn fast_mode_on_opus_shares_the_one_settings_flag() {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(false, Some("opus"));
    let session = request.native_session_id.0.clone();

    request.controls.options.fast_mode = Some(true);
    request.subagents = Subagents::Off;

    let args = run(&fake, request).await;

    assert_eq!(
        args,
        expected(&[
            "--session-id",
            &session,
            "--model",
            "opus",
            "--settings",
            r#"{"fastMode":true,"permissions":{"deny":["Agent","Task"]}}"#,
        ])
    );
}

#[tokio::test]
async fn options_a_model_lacks_pass_no_settings() {
    let fake = fake("replay", "text-turn.jsonl");
    let mut request = fake.request(false, Some("sonnet"));
    let session = request.native_session_id.0.clone();

    request.controls.options.fast_mode = Some(true);
    request.controls.options.thinking = Some(false);

    let args = run(&fake, request).await;

    assert_eq!(
        args,
        expected(&["--session-id", &session, "--model", "sonnet"])
    );
}
