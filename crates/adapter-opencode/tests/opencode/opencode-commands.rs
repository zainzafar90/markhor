/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/testkit/fixtures/opencode2_command/opencode_transcript.ndjson */
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use serde_json::{Value, json};

use crate::fake_opencode::{FakeOpenCode, collect, ended, fake_with, fast_timeouts, text_of};

fn listing() -> Value {
    serde_json::from_str(include_str!("../fixtures/t3/command-list.json")).unwrap()
}

fn rig(scenario: &str) -> FakeOpenCode {
    fake_with(scenario, json!({ "command_list": listing() }))
}

async fn names(fake: &FakeOpenCode) -> Vec<String> {
    let commands = fake
        .adapter(fast_timeouts())
        .probe_commands(&fake.cwd)
        .await
        .unwrap()
        .unwrap();

    commands.into_iter().map(|command| command.name).collect()
}

async fn run(fake: &FakeOpenCode, text: &str) -> Vec<AdapterEvent> {
    let mut request = fake.request();

    request.text = text.to_owned();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await
}

#[tokio::test]
async fn an_idle_adapter_lists_only_compact_and_starts_no_server() {
    let fake = rig("text-turn");

    assert_eq!(names(&fake).await, ["compact"]);
    assert!(!fake.log.join("requests.jsonl").exists());
}

#[tokio::test]
async fn a_running_server_lists_its_commands_for_the_chat_folder() {
    let fake = rig("../t3/command-real");
    let adapter = fake.adapter(fast_timeouts());
    let mut handle = adapter.start_turn(fake.request()).unwrap();

    collect(&mut handle).await;

    let commands = adapter.probe_commands(&fake.cwd).await.unwrap().unwrap();
    let listed: Vec<&str> = commands
        .iter()
        .map(|command| command.name.as_str())
        .collect();
    let asked = fake.calls("GET", "/api/command");

    assert_eq!(listed, ["compact", "init", "review", "hello", "hello2"]);
    assert_eq!(
        commands[3].description.as_deref(),
        Some("Say hello to the workspace")
    );
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0]["directory"],
        fake.cwd.display().to_string().as_str()
    );
}

#[tokio::test]
async fn a_listed_slash_command_runs_through_the_command_route() {
    let fake = rig("../t3/command-real");
    let events = run(&fake, "/hello WORLD").await;
    let commands = fake.calls("POST", "/api/session/ses_fake1/command");

    assert_eq!(commands.len(), 1);
    assert_eq!(
        commands[0]["body"],
        json!({ "name": "hello", "text": "WORLD" })
    );
    assert!(
        fake.calls("POST", "/api/session/ses_fake1/prompt")
            .is_empty()
    );
    assert_eq!(text_of(&events), "HELLO WORLD");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn an_unlisted_slash_text_goes_out_as_a_plain_prompt() {
    let fake = rig("text-turn");
    let events = run(&fake, "/nothing here").await;
    let prompts = fake.calls("POST", "/api/session/ses_fake1/prompt");

    assert!(
        fake.calls("POST", "/api/session/ses_fake1/command")
            .is_empty()
    );
    assert_eq!(prompts.len(), 1);
    assert_eq!(prompts[0]["body"]["text"], "/nothing here");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_command_turn_records_the_message_id_opencode_chose() {
    let fake = rig("../t3/command-real");
    let events = run(&fake, "/hello WORLD").await;
    let refs: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::NativeTurn { turn_ref } => Some(turn_ref.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(refs, ["msg_0f0d833f4001DhEyXmiqfz0kcF"]);
}

#[tokio::test]
async fn a_drop_before_delivery_still_records_the_command_message_id() {
    let fake = rig("command-drop");
    let events = run(&fake, "/hello WORLD").await;
    let refs: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::NativeTurn { turn_ref } => Some(turn_ref.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(refs, ["msg_command_user"]);
    assert_eq!(text_of(&events), "HELLO WORLD");
}

#[tokio::test]
async fn a_drop_never_adopts_a_message_from_before_dispatch() {
    let fake = rig("command-drop-after-turn");
    let events = run(&fake, "/hello WORLD").await;
    let refs: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::NativeTurn { turn_ref } => Some(turn_ref.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(refs, ["msg_command_user"]);
    assert_eq!(text_of(&events), "HELLO WORLD");
}

#[tokio::test]
async fn the_boundary_is_read_before_the_command_is_dispatched() {
    let fake = fake_with(
        "command-drop-after-turn",
        json!({ "command_list": listing(), "message_delay": 0.5 }),
    );
    let events = run(&fake, "/hello WORLD").await;
    let refs: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::NativeTurn { turn_ref } => Some(turn_ref.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(refs, ["msg_command_user"]);
}

#[tokio::test]
async fn a_failed_command_lookup_stops_the_turn_before_any_prompt() {
    let fake = fake_with("text-turn", json!({ "command_list": { "data": "broken" } }));
    let events = run(&fake, "/hello WORLD").await;

    assert!(
        fake.calls("POST", "/api/session/ses_fake1/prompt")
            .is_empty()
    );
    assert!(
        fake.calls("POST", "/api/session/ses_fake1/command")
            .is_empty()
    );
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(reason),
        } if reason.contains("command")
    ));
}

#[tokio::test]
async fn a_command_that_errors_may_have_run_so_it_is_not_reported_rejected() {
    let fake = fake_with(
        "text-turn",
        json!({ "command_list": listing(), "prompt_failure": "lost" }),
    );
    let events = run(&fake, "/hello WORLD").await;

    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/command").len(),
        1
    );
    assert!(!matches!(
        ended(&events),
        AdapterEvent::Ended {
            error: Some(reason),
            ..
        } if reason.contains("rejected")
    ));
}
