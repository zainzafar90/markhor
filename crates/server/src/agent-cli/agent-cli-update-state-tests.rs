use markhor_contract::agent_cli::UpdateOutcome;
use markhor_contract::harness::Harness;

use super::{Begin, Updates};
use crate::agent_cli::run::Stream;
use crate::agent_cli::update_outcome::Finish;

fn begun(updates: &Updates, harness: Harness) -> Begin {
    updates.begin(harness, Some("1.0.0".to_owned()), "t0".to_owned())
}

#[test]
fn a_second_start_while_one_runs_follows_the_first() {
    let updates = Updates::default();
    let Begin::Started { run, .. } = begun(&updates, Harness::Codex) else {
        panic!("first start must run");
    };

    run.push(Stream::Out, b"working\n");

    let Begin::Already(live) = begun(&updates, Harness::Codex) else {
        panic!("second start must follow the first");
    };

    assert_eq!(live.view().output, "working");
    assert_eq!(updates.running(), vec![Harness::Codex]);
}

#[test]
fn another_agent_may_update_at_the_same_time() {
    let updates = Updates::default();

    begun(&updates, Harness::Codex);

    assert!(matches!(
        begun(&updates, Harness::Claude),
        Begin::Started { .. }
    ));
}

fn done() -> Finish {
    Finish {
        outcome: UpdateOutcome::Updated,
        to_version: Some("2.0.0".to_owned()),
        exit_code: Some(0),
        last_line: None,
    }
}

#[test]
fn a_finished_update_stops_holding_its_agent_and_keeps_its_result() {
    let updates = Updates::default();
    let Begin::Started { run, .. } = begun(&updates, Harness::Pi) else {
        panic!("must start");
    };

    run.finish(done(), Some("t1".to_owned()));

    let view = updates.view(Harness::Pi).unwrap();

    assert!(updates.running().is_empty());
    assert_eq!(view.outcome, UpdateOutcome::Updated);
    assert_eq!(view.ended_at.as_deref(), Some("t1"));
    assert!(matches!(
        begun(&updates, Harness::Pi),
        Begin::Started { .. }
    ));
}

#[test]
fn a_refused_start_puts_the_previous_result_back() {
    let updates = Updates::default();
    let Begin::Started { run: first, .. } = begun(&updates, Harness::Pi) else {
        panic!("must start");
    };

    first.finish(done(), Some("t1".to_owned()));

    let Begin::Started { previous, .. } = begun(&updates, Harness::Pi) else {
        panic!("must start again");
    };

    updates.cancel(Harness::Pi, previous);

    assert_eq!(
        updates.view(Harness::Pi).unwrap().outcome,
        UpdateOutcome::Updated
    );
    assert!(updates.running().is_empty());
}
