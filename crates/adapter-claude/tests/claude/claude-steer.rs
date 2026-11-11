use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnHandle};
use markhor_contract::ids::CommandId;
use markhor_contract::turn_input::SteerInput;
use serde_json::Value;

use crate::fake_claude::{FakeClaude, collect, ended, fake, fast_timeouts, next_event};

pub fn steer_fake(frames: &str, plan: &str, steers: usize) -> FakeClaude {
    let fake = fake("steer", frames);

    fake.env("FAKE_CLAUDE_LIFECYCLE", "1");
    fake.env("FAKE_CLAUDE_STEER", plan);
    fake.env("FAKE_CLAUDE_STEERS", &steers.to_string());

    fake
}

pub async fn steer(handle: &TurnHandle, text: &str) -> CommandId {
    let command_id = CommandId::new_v7();
    let input = SteerInput {
        command_id,
        text: text.to_owned(),
    };

    handle.steers.send(input).await.unwrap();

    command_id
}

pub async fn wait_for(handle: &mut TurnHandle, wanted: fn(&AdapterEvent) -> bool) {
    loop {
        match next_event(handle).await {
            Some(event) if wanted(&event) => return,
            Some(_) => continue,
            None => panic!("turn ended early"),
        }
    }
}

pub fn delivered(events: &[AdapterEvent]) -> Vec<CommandId> {
    events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::SteerDelivered { command_id } => Some(*command_id),
            _ => None,
        })
        .collect()
}

pub fn stdin_lines(fake: &FakeClaude) -> Vec<Value> {
    fake.logged("stdin")
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

pub async fn wait_for_stdin(fake: &FakeClaude, lines: usize) {
    for _ in 0..100 {
        let logged = std::fs::read_to_string(fake.log.join("stdin")).unwrap_or_default();

        if logged.lines().count() >= lines {
            return;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    panic!("stdin never reached {lines} lines");
}

fn is_text(event: &AdapterEvent) -> bool {
    matches!(event, AdapterEvent::TextDelta(_))
}

pub fn is_tool(event: &AdapterEvent) -> bool {
    matches!(event, AdapterEvent::ToolCall { .. })
}

pub fn completed() -> AdapterEvent {
    AdapterEvent::Ended {
        status: TurnEndStatus::Completed,
        error: None,
    }
}

#[tokio::test]
async fn a_steer_goes_in_as_a_now_priority_user_message_with_its_own_uuid() {
    let fake = steer_fake("steer-turn.jsonl", "take", 1);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, is_text).await;

    let command_id = steer(&handle, "Use tabs instead").await;
    let events = collect(&mut handle).await;
    let line = &stdin_lines(&fake)[1];

    assert_eq!(*ended(&events), completed());
    assert_eq!(delivered(&events), vec![command_id]);
    assert_eq!(line["type"], "user");
    assert_eq!(line["priority"], "now");
    assert_eq!(line["message"]["role"], "user");
    assert_eq!(line["message"]["content"], "Use tabs instead");
    assert!(line["parent_tool_use_id"].is_null());
    assert!(uuid::Uuid::parse_str(line["uuid"].as_str().unwrap()).is_ok());
    assert_ne!(
        line["uuid"],
        stdin_lines(&fake)[0]["uuid"],
        "not the prompt's uuid"
    );
}

#[tokio::test]
async fn a_steer_while_a_tool_runs_waits_for_it_with_next_priority() {
    let fake = steer_fake("steer-tool.jsonl", "take", 1);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, is_tool).await;
    steer(&handle, "Then run the tests").await;

    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), completed());
    assert_eq!(
        stdin_lines(&fake)[1]["priority"],
        "next",
        "now would abort the tool"
    );
}

#[tokio::test]
async fn a_steer_while_a_sub_agent_runs_moves_it_to_the_background_first() {
    let fake = steer_fake("steer-subagent.jsonl", "take", 1);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, is_tool).await;
    steer(&handle, "Change course").await;

    let events = collect(&mut handle).await;
    let lines = stdin_lines(&fake);

    assert_eq!(*ended(&events), completed());
    assert_eq!(lines[1]["type"], "control_request");
    assert_eq!(lines[1]["request"]["subtype"], "background_tasks");
    assert_eq!(lines[1]["request"]["tool_use_id"], "toolu_01");
    assert_eq!(lines[2]["priority"], "now", "the move came first");
}

#[tokio::test]
async fn three_steers_are_delivered_once_each_in_the_order_sent() {
    let fake = steer_fake("steer-turn.jsonl", "take", 3);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, is_text).await;

    let first = steer(&handle, "one").await;
    let second = steer(&handle, "two").await;
    let third = steer(&handle, "three").await;
    let events = collect(&mut handle).await;
    let texts: Vec<Value> = stdin_lines(&fake)[1..]
        .iter()
        .map(|line| line["message"]["content"].clone())
        .collect();

    assert_eq!(*ended(&events), completed());
    assert_eq!(delivered(&events), vec![first, second, third]);
    assert_eq!(texts, ["one", "two", "three"]);
}

#[tokio::test]
async fn a_steer_the_agent_never_started_is_not_reported_delivered() {
    let fake = steer_fake("steer-turn.jsonl", "take", 2);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, is_text).await;
    steer(&handle, "only queued").await;
    wait_for_stdin(&fake, 2).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert!(delivered(&events).is_empty(), "stop clears waiting steers");
}

#[tokio::test]
async fn capabilities_report_native_steer() {
    let fake = fake("replay", "text-turn.jsonl");

    assert!(markhor_contract::adapter::Adapter::capabilities(&fake.adapter(fast_timeouts())).steer);
}
