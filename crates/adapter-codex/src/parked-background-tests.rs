use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};

use super::Background;

const LONG: &str = include_str!("../tests/fixtures/frames/long-tool-turn.jsonl");
const LATE: &str = include_str!("../tests/fixtures/frames/text-turn-late.jsonl");

fn command(id: &str, text: &str) -> BackgroundTask {
    BackgroundTask {
        id: id.to_owned(),
        kind: BackgroundTaskKind::Command,
        description: text.to_owned(),
    }
}

/* frames only; the fake's SLEEP lines are not JSON */
fn frames(capture: &str) -> impl Iterator<Item = &str> {
    capture.lines().filter(|line| line.starts_with('{'))
}

#[test]
fn a_command_is_listed_while_in_progress_and_gone_when_completed() {
    let mut background = Background::default();
    let mut lists = Vec::new();

    for line in frames(LONG) {
        if background.observe(line) {
            lists.push(background.commands().to_vec());
        }
    }

    assert_eq!(
        lists,
        vec![vec![command("cmd_1", "cargo build")], Vec::new()]
    );
}

#[test]
fn a_command_started_after_the_turn_ended_stays_listed_with_its_text() {
    let mut background = Background::default();

    for line in frames(LATE) {
        background.observe(line);
    }

    assert_eq!(background.commands(), [command("bg_1", "sleep 60")]);
    assert!(background.busy());
}

#[test]
fn other_items_and_output_never_enter_the_list() {
    let mut background = Background::default();
    let text = r#"{"method":"item/started","params":{"item":{"type":"agentMessage","id":"m1"}}}"#;
    let delta =
        r#"{"method":"item/commandExecution/outputDelta","params":{"itemId":"c1","delta":"x"}}"#;

    assert!(!background.observe(text));
    assert!(!background.observe(delta));
    assert!(background.commands().is_empty());
    assert!(background.busy());
}

#[test]
fn a_second_open_command_keeps_the_first_in_start_order() {
    let mut background = Background::default();
    let start = |id: &str, text: &str| {
        format!(
            r#"{{"method":"item/started","params":{{"item":{{"type":"commandExecution","id":"{id}","command":"{text}","status":"inProgress"}}}}}}"#
        )
    };

    background.observe(&start("a", "one"));
    background.observe(&start("b", "two"));

    assert_eq!(
        background.commands(),
        [command("a", "one"), command("b", "two")]
    );
}
