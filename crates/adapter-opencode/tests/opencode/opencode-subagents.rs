use markhor_contract::adapter::TurnRequest;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::NativeSessionId;
use serde_json::{Value, json};

use crate::controls::ask_rules;
use crate::fake_opencode::{FakeOpenCode, collect, fake, fake_with, fast_timeouts};

const RESUMED: &str = "/api/session/ses_existing7";

fn denial() -> Value {
    json!({"action": "subagent", "resource": "*", "effect": "deny"})
}

fn with_ask(rules: &[Value]) -> Vec<Value> {
    [ask_rules().as_slice(), rules].concat()
}

fn request(fake: &FakeOpenCode, resume: bool, subagents: Subagents) -> TurnRequest {
    let mut request = TurnRequest {
        subagents,
        ..fake.request()
    };

    if resume {
        request.resume = true;
        request.native_session_id = NativeSessionId("ses_existing7".into());
    }

    request
}

async fn run(fake: &FakeOpenCode, request: TurnRequest) {
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;
}

#[tokio::test]
async fn a_new_session_denies_subagents_only_when_off() {
    for (subagents, permissions) in [
        (Subagents::Off, with_ask(&[denial()])),
        (Subagents::On, ask_rules()),
    ] {
        let fake = fake("text-turn");

        run(&fake, request(&fake, false, subagents)).await;

        let body = &fake.calls("POST", "/api/session")[0]["body"];

        assert_eq!(body["permissions"], json!(permissions), "{subagents:?}");
    }
}

#[tokio::test]
async fn a_resumed_session_gains_or_drops_only_our_denial() {
    let user = json!({"action": "webfetch", "resource": "*", "effect": "ask"});
    let ours = with_ask(&[denial()]);
    let users_then = |rules: &[Value]| [std::slice::from_ref(&user), rules].concat();
    let cases = [
        (vec![user.clone()], Subagents::Off, Some(users_then(&ours))),
        (users_then(&ours), Subagents::Off, None),
        (
            users_then(&ours),
            Subagents::On,
            Some(users_then(&ask_rules())),
        ),
        (users_then(&ask_rules()), Subagents::On, None),
    ];

    for (existing, subagents, patched) in cases {
        let fake = fake_with("text-turn", json!({ "permissions": existing }));

        run(&fake, request(&fake, true, subagents)).await;

        let sent: Vec<Value> = fake
            .calls("PATCH", RESUMED)
            .iter()
            .map(|call| call["body"]["permissions"].clone())
            .collect();
        let expected: Vec<Value> = patched.into_iter().map(Value::from).collect();

        assert_eq!(sent, expected, "{subagents:?} over {existing:?}");
    }
}
