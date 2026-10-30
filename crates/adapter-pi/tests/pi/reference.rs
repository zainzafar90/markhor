use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::project::ReferenceDir;

use crate::fake_pi::{FakePi, collect, ended, fake, fast_timeouts};

fn with_reference(fake: &FakePi) -> TurnRequest {
    let refs = fake.root.path().join("refs");
    let mut request = fake.request(false, None);

    std::fs::create_dir(&refs).unwrap();
    request.references = vec![ReferenceDir {
        path: refs.display().to_string(),
        hint: None,
    }];

    request
}

#[tokio::test]
async fn writes_into_a_reference_folder_are_denied_through_the_guard() {
    let fake = fake("turn", "reference-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), with_reference(&fake));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );

    let replies: Vec<_> = fake
        .sent()
        .into_iter()
        .filter(|line| line["type"] == "extension_ui_response")
        .collect();
    let denied = replies[0]["value"].as_str().unwrap();

    assert_eq!(replies[0]["id"], "g1");
    assert!(
        denied.starts_with("Denied in Markhor: ../refs/a.rs"),
        "{denied}"
    );
    assert_eq!(replies[1]["id"], "g2");
    assert_eq!(replies[1]["value"], "allow");

    let args = fake.args();
    let at = args.iter().position(|arg| arg == "--extension").unwrap();
    let guard = std::path::Path::new(&args[at + 1]);

    assert!(
        fake.logged("extension.ts")
            .contains("markhor.reference-write")
    );
    assert!(!guard.exists(), "guard folder removed after the turn");
    assert!(
        events.iter().any(|event| matches!(
            event,
            AdapterEvent::ToolResult { is_error: true, output, .. } if output == "Denied in Markhor"
        )),
        "pi's blocked write is reported"
    );
}

#[tokio::test]
async fn a_guard_pi_did_not_load_stops_the_turn_before_the_prompt() {
    let fake = fake("noguard", "reference-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), with_reference(&fake));
    let events = collect(&mut handle).await;

    assert_eq!(
        events,
        [AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(
                "pi did not load Markhor's reference guard, so reference folders would be writable"
                    .into()
            ),
        }]
    );

    let sent: Vec<_> = fake
        .sent()
        .iter()
        .map(|line| line["type"].clone())
        .collect();

    assert_eq!(sent, ["get_state", "get_commands"]);
}
