use markhor_contract::adapter::{Adapter, AdapterError, TurnRequest};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::project::ReferenceDir;
use serde_json::{Value, json};

use crate::controls::ask_rules;
use crate::fake_opencode::{FakeOpenCode, collect, fake, fake_with, fast_timeouts};

fn with_references(fake: &FakeOpenCode, names: &[&str]) -> TurnRequest {
    let mut request = fake.request();

    for name in names {
        let dir = fake.cwd.join("..").join(name);

        std::fs::create_dir_all(&dir).unwrap();
        request.references.push(ReferenceDir {
            path: format!("{}/", dir.display()),
            hint: None,
        });
    }

    request
}

/* macOS temp dirs sit behind /var -> /private/var */
fn expected_rules(fake: &FakeOpenCode, names: &[&str]) -> Vec<Value> {
    let parent = fake.cwd.parent().unwrap();
    let real = parent.canonicalize().unwrap();
    let mut spellings = vec![parent.to_path_buf()];

    if real != parent {
        spellings.push(real);
    }

    names
        .iter()
        .flat_map(|name| spellings.iter().map(|base| base.join(name)).collect::<Vec<_>>())
        .flat_map(|root| {
            let root = root.display().to_string();

            [
                json!({"action": "external_directory", "resource": format!("{root}/*"), "effect": "allow"}),
                json!({"action": "edit", "resource": root, "effect": "deny"}),
                json!({"action": "edit", "resource": format!("{root}/*"), "effect": "deny"}),
            ]
        })
        .collect()
}

async fn created_body(fake: &FakeOpenCode, request: TurnRequest) -> Value {
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    fake.calls("POST", "/api/session")[0]["body"].clone()
}

#[tokio::test]
async fn a_new_session_carries_rules_for_each_reference() {
    for names in [&[][..], &["refs"], &["refs", "docs"]] {
        let fake = fake("text-turn");
        let request = with_references(&fake, names);
        let cwd = fake.cwd.display().to_string();
        let mut rules = ask_rules();

        rules.extend(expected_rules(&fake, names));

        let body = json!({"location": {"directory": cwd}, "permissions": rules});

        assert_eq!(created_body(&fake, request).await, body, "{names:?}");
    }
}

fn resumed(fake: &FakeOpenCode, names: &[&str]) -> TurnRequest {
    let mut request = with_references(fake, names);

    request.resume = true;
    request.native_session_id = NativeSessionId("ses_existing7".into());

    request
}

#[tokio::test]
async fn a_resumed_session_gets_the_rules_appended_after_its_own() {
    let user = json!({"action": "webfetch", "resource": "*", "effect": "ask"});
    let fake = fake_with("text-turn", json!({"permissions": [user]}));
    let request = resumed(&fake, &["refs"]);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let mut rules = vec![user];

    rules.extend(ask_rules());
    rules.extend(expected_rules(&fake, &["refs"]));

    assert_eq!(
        fake.calls("PATCH", "/api/session/ses_existing7")[0]["body"],
        json!({"permissions": rules})
    );
}

#[tokio::test]
async fn resumes_whose_rules_are_already_in_place_send_no_update() {
    let fake = fake_with("text-turn", json!({"permissions": ask_rules()}));
    let settled = crate::fake_opencode::fake("text-turn");
    let config = settled.cwd.join("fake-opencode.json");
    let mut script: Value =
        serde_json::from_str(&std::fs::read_to_string(&config).unwrap()).unwrap();
    let mut rules = ask_rules();

    rules.extend(expected_rules(&settled, &["refs"]));
    script["permissions"] = rules.into();
    std::fs::write(&config, script.to_string()).unwrap();

    for (fake, names) in [(&fake, &[][..]), (&settled, &["refs"][..])] {
        let (_adapter, mut handle) = fake.start(fast_timeouts(), resumed(fake, names));

        collect(&mut handle).await;

        assert!(fake.calls("PATCH", "/api/session/ses_existing7").is_empty());
    }
}

#[tokio::test]
async fn a_missing_reference_folder_fails_the_turn_up_front() {
    let fake = fake("text-turn");
    let mut request = fake.request();

    request.references.push(ReferenceDir {
        path: fake.cwd.join("../gone").display().to_string(),
        hint: None,
    });

    let result = fake.adapter(fast_timeouts()).start_turn(request);

    assert!(
        matches!(result, Err(AdapterError::InvalidRequest(ref reason)) if reason.contains("gone")),
        "{:?}",
        result.err()
    );
}
