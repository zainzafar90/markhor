use std::time::Duration;

use markhor_adapter_acp::AcpAdapter;
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus, TurnImage};
use markhor_contract::run_end::NoticeKind;
use serde_json::json;

use crate::fake_acp::{FakeAcp, ended, fast, run_to_end, start, text_of};

fn chunk(kind: &str, text: &str) -> serde_json::Value {
    json!({ "update": { "sessionUpdate": kind, "content": { "type": "text", "text": text } } })
}

#[tokio::test]
async fn images_ride_as_content_blocks_only_when_the_agent_takes_them() {
    for (takes, expected) in [(true, "image"), (false, "text")] {
        let fake = FakeAcp::new(json!({ "image": takes, "prompt": [] }));
        let path = fake.root.path().join("a.png");

        std::fs::write(&path, b"\x89PNG").unwrap();

        let mut request = fake.request("look");

        request.images = vec![TurnImage {
            path,
            mime: "image/png".to_owned(),
            name: "a.png".to_owned(),
        }];

        let (_adapter, mut handle) = start(&fake, request);

        run_to_end(&mut handle).await;

        let prompt = fake
            .received()
            .into_iter()
            .find(|message| message["method"] == "session/prompt")
            .unwrap();

        assert_eq!(
            prompt["params"]["prompt"][1]["type"], expected,
            "takes={takes}"
        );
    }
}

#[tokio::test]
async fn an_offered_model_is_set_before_the_prompt_and_an_unoffered_one_fails_the_turn() {
    let models = json!({ "current": "fast", "available": ["fast", "deep"] });
    let fake = FakeAcp::new(json!({ "models": models, "prompt": [] }));
    let mut request = fake.request("hi");

    request.model = Some("deep".to_owned());

    let (_adapter, mut handle) = start(&fake, request);

    assert_eq!(
        ended(&run_to_end(&mut handle).await).0,
        TurnEndStatus::Completed
    );
    assert_eq!(
        fake.methods(),
        [
            "initialize",
            "session/new",
            "session/set_model",
            "session/prompt"
        ]
    );

    let fake = FakeAcp::new(json!({ "models": models, "prompt": [] }));
    let mut request = fake.request("hi");

    request.model = Some("nope".to_owned());

    let (_adapter, mut handle) = start(&fake, request);
    let (status, error) = ended(&run_to_end(&mut handle).await);

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(error.unwrap().contains("nope"));
    assert!(!fake.methods().contains(&"session/prompt".to_owned()));
}

#[tokio::test]
async fn silence_shows_a_stalled_notice_and_the_turn_keeps_running() {
    let fake =
        FakeAcp::new(json!({ "prompt": [{ "sleep": 1.2 }, chunk("agent_message_chunk", "late")] }));
    let mut timeouts = fast();

    timeouts.silence = Duration::from_millis(300);

    let adapter = AcpAdapter::new(fake.spec(), timeouts).unwrap();
    let mut handle = adapter.start_turn(fake.request("hi")).unwrap();
    let events = run_to_end(&mut handle).await;
    let stalled = events.iter().find_map(|event| match event {
        AdapterEvent::Notice(notice) if notice.kind == NoticeKind::Stalled => {
            Some(notice.text.clone())
        }
        _ => None,
    });

    assert!(stalled.unwrap().starts_with("No activity from Fake"));
    assert_eq!(text_of(&events), "late");
    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
}

#[tokio::test]
async fn the_command_probe_lists_the_agents_commands_without_sending_a_prompt() {
    let fake = FakeAcp::new(json!({ "commands": [
        { "name": "web", "description": "Search the web" }, { "name": "plan" }] }));
    let commands = fake
        .adapter()
        .probe_commands(&fake.cwd)
        .await
        .unwrap()
        .unwrap();
    let names: Vec<&str> = commands
        .iter()
        .map(|command| command.name.as_str())
        .collect();

    assert_eq!(names, ["web", "plan"]);
    assert!(!fake.methods().contains(&"session/prompt".to_owned()));
}
