use markhor_contract::adapter::{Adapter, AdapterError, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::ids::NativeSessionId;
use serde_json::{Value, json};

use crate::fake_opencode::{FakeOpenCode, collect, fake, fake_with, fast_timeouts};

const RESUMED: &str = "/api/session/ses_existing7";

fn rule(action: &str, effect: &str) -> Value {
    json!({"action": action, "resource": "*", "effect": effect})
}

pub fn ask_rules() -> Vec<Value> {
    vec![
        rule("edit", "ask"),
        rule("shell", "ask"),
        rule("bash", "ask"),
    ]
}

fn resumed(fake: &FakeOpenCode) -> TurnRequest {
    let mut request = fake.request();

    request.resume = true;
    request.native_session_id = NativeSessionId("ses_existing7".into());

    request
}

async fn run(fake: &FakeOpenCode, request: TurnRequest) {
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;
}

fn agents(fake: &FakeOpenCode, session: &str) -> Vec<Value> {
    fake.calls("POST", &format!("/api/session/{session}/agent"))
        .into_iter()
        .map(|call| call["body"].clone())
        .collect()
}

#[tokio::test]
async fn full_access_allows_everything_before_our_denials() {
    let fake = fake("text-turn");
    let mut request = fake.request();

    request.controls.permission_mode = PermissionMode::FullAccess;
    request.subagents = markhor_contract::chat_settings::Subagents::Off;

    run(&fake, request).await;

    assert_eq!(
        fake.calls("POST", "/api/session")[0]["body"]["permissions"],
        json!([rule("*", "allow"), {"action": "subagent", "resource": "*", "effect": "deny"}])
    );
}

#[tokio::test]
async fn a_resumed_session_swaps_the_old_modes_rules_for_the_new() {
    let user = rule("webfetch", "ask");
    let mut existing = vec![user.clone()];

    existing.extend(ask_rules());

    let fake = fake_with("text-turn", json!({ "permissions": existing }));
    let mut request = resumed(&fake);

    request.controls.permission_mode = PermissionMode::AutoAcceptEdits;

    run(&fake, request).await;

    assert_eq!(
        fake.calls("PATCH", RESUMED)[0]["body"]["permissions"],
        json!([
            user,
            rule("edit", "allow"),
            rule("shell", "ask"),
            rule("bash", "ask")
        ])
    );
}

#[tokio::test]
async fn plan_moves_a_new_session_to_the_plan_agent_without_mode_rules() {
    let fake = fake("text-turn");
    let mut request = fake.request();

    request.controls.plan = PlanMode::On;

    run(&fake, request).await;

    let created = &fake.calls("POST", "/api/session")[0]["body"];

    assert_eq!(agents(&fake, "ses_fake1"), [json!({"agent": "plan"})]);
    assert!(created.get("permissions").is_none(), "{created}");
}

#[tokio::test]
async fn the_agent_switches_only_when_plan_changes() {
    let cases = [
        (Some("plan"), PlanMode::Off, vec![json!({"agent": "build"})]),
        (Some("plan"), PlanMode::On, Vec::new()),
        (Some("build"), PlanMode::Off, Vec::new()),
        (None, PlanMode::Off, Vec::new()),
    ];

    for (current, plan, switched) in cases {
        let fake = fake_with("text-turn", json!({ "agent": current }));
        let mut request = resumed(&fake);

        request.controls.plan = plan;

        run(&fake, request).await;

        assert_eq!(
            agents(&fake, "ses_existing7"),
            switched,
            "{current:?} {plan:?}"
        );
    }
}

#[tokio::test]
async fn effort_rides_on_the_folder_default_model_as_its_variant() {
    let fake = fake("text-turn");
    let mut request = fake.request();

    request.controls.effort = Some("high".to_owned());

    run(&fake, request).await;

    assert_eq!(
        fake.calls("POST", "/api/session")[0]["body"]["model"],
        json!({"providerID": "opencode", "id": "base", "variant": "high"})
    );
}

#[tokio::test]
async fn auto_mode_is_refused_before_opencode_starts() {
    let fake = fake("text-turn");
    let mut request = fake.request();

    request.controls.permission_mode = PermissionMode::Auto;

    let started = fake.adapter(fast_timeouts()).start_turn(request);

    assert!(matches!(started, Err(AdapterError::InvalidRequest(_))));
    assert!(!fake.log.join("args").exists());
}
