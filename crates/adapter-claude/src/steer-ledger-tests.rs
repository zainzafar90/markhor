use std::time::Duration;

use serde_json::Value;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::ids::CommandId;
use zenro_contract::turn_input::SteerInput;

use super::SteerLedger;
use crate::ending::TurnEnd;
use crate::wire::parse_frame;

fn written(ledger: &mut SteerLedger) -> (CommandId, String) {
    let command_id = CommandId::new_v7();
    let line = ledger.write(SteerInput {
        command_id,
        text: "steer".to_owned(),
    });
    let line: Value = serde_json::from_str(&line).unwrap();

    (command_id, line["uuid"].as_str().unwrap().to_owned())
}

fn lifecycle(ledger: &mut SteerLedger, uuid: &str, state: &str) -> super::Taken {
    let line =
        format!(r#"{{"type":"command_lifecycle","command_uuid":"{uuid}","state":"{state}"}}"#);

    ledger.observe(&parse_frame(&line).unwrap())
}

fn done() -> TurnEnd {
    TurnEnd::new(TurnEndStatus::Completed, None)
}

#[test]
fn a_later_steer_starting_confirms_every_earlier_one_in_order() {
    let mut ledger = SteerLedger::default();
    let (first, _) = written(&mut ledger);
    let (second, uuid) = written(&mut ledger);

    assert!(lifecycle(&mut ledger, &uuid, "queued").delivered.is_empty());
    assert_eq!(
        lifecycle(&mut ledger, &uuid, "started").delivered,
        vec![first, second]
    );
    assert!(
        lifecycle(&mut ledger, &uuid, "completed")
            .delivered
            .is_empty(),
        "once each"
    );
    assert!(ledger.settled());
}

#[test]
fn a_replayed_user_message_confirms_its_steer() {
    let mut ledger = SteerLedger::default();
    let (command_id, uuid) = written(&mut ledger);
    let replay = format!(r#"{{"type":"user","uuid":"{uuid}","message":{{"content":"steer"}}}}"#);

    assert_eq!(
        ledger.observe(&parse_frame(&replay).unwrap()).delivered,
        vec![command_id]
    );
}

#[test]
fn a_cancelled_steer_is_not_delivered_and_releases_the_end_once_none_wait() {
    let mut ledger = SteerLedger::default();
    let (_, first) = written(&mut ledger);
    let (_, second) = written(&mut ledger);

    assert!(ledger.result(done(), None, false, false).is_none(), "held");

    let one = lifecycle(&mut ledger, &first, "cancelled");
    let both = lifecycle(&mut ledger, &second, "failed");

    assert!(one.delivered.is_empty() && one.released.is_none());
    assert!(both.delivered.is_empty());
    assert_eq!(both.released.map(|ending| ending.end), Some(done()));
}

#[test]
fn the_settle_wait_depends_on_what_the_cli_reported() {
    let mut ledger = SteerLedger::default();

    assert_eq!(ledger.settle(true), None, "nothing held");

    let (_, uuid) = written(&mut ledger);

    ledger.result(done(), None, false, false);

    assert_eq!(ledger.settle(false), Some(Duration::from_secs(5)));
    assert_eq!(ledger.settle(true), Some(Duration::from_secs(30)));

    lifecycle(&mut ledger, &uuid, "queued");

    assert_eq!(ledger.settle(true), None, "a queued steer always settles");
    assert!(ledger.release().is_some());
    assert!(!ledger.settled(), "the steer was never taken");
}

#[test]
fn an_abort_after_a_delivered_steer_is_swallowed_but_an_interrupt_ends() {
    let mut ledger = SteerLedger::default();
    let (_, uuid) = written(&mut ledger);

    lifecycle(&mut ledger, &uuid, "started");

    let failed = TurnEnd::new(TurnEndStatus::Failed, None);

    assert!(ledger.result(failed.clone(), None, true, false).is_none());
    assert!(ledger.result(failed.clone(), None, true, true).is_some());
    assert!(
        SteerLedger::default()
            .result(failed, None, true, false)
            .is_some(),
        "no steer"
    );
}

#[test]
fn a_steer_uses_next_while_a_top_level_tool_runs() {
    let mut ledger = SteerLedger::default();
    let call = AdapterEvent::ToolCall {
        tool_id: "t".into(),
        name: "Bash".into(),
        input: "{}".into(),
    };
    let priority = |ledger: &mut SteerLedger| {
        let line = ledger.write(SteerInput {
            command_id: CommandId::new_v7(),
            text: "x".into(),
        });

        serde_json::from_str::<Value>(&line).unwrap()["priority"].clone()
    };

    ledger.inbox.track_tools(&[call]);

    assert_eq!(priority(&mut ledger), "next");

    ledger.result(done(), None, false, false);

    assert_eq!(priority(&mut ledger), "now", "a result closes every call");
}

#[test]
fn a_stop_abandons_waiting_steers() {
    let mut ledger = SteerLedger::default();
    let (_, uuid) = written(&mut ledger);

    ledger.clear();

    assert!(
        lifecycle(&mut ledger, &uuid, "started")
            .delivered
            .is_empty()
    );
    assert!(!ledger.settled(), "the process may still run it");
}
