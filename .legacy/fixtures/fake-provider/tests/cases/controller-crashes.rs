use crate::support::controller::Controller;
use crate::support::{CounterHome, Fixture};

#[test]
fn dispatch_intent_survives_controller_death_without_automatic_send() {
    let home = CounterHome::new();
    let mut provider = Fixture::spawn(&home, 42);
    let mut controller = Controller::spawn(&home);
    controller.send("dispatch 9 plain");
    controller.barrier("before_send");
    assert_eq!(controller.state()["outcome"], "dispatch_unknown");
    controller.no_command();
    controller.kill();
    provider.no_event();
    assert_eq!(home.value(), 0);
    for _ in 0..2 {
        let mut restarted = Controller::spawn(&home);
        assert_eq!(restarted.state()["outcome"], "unknown");
        restarted.no_command();
        restarted.send("send");
        assert_eq!(restarted.wait().code(), Some(2));
        restarted.no_commands_through_eof();
    }
}

use crate::support::controller_scenario::{ack, dispatch, persist, receive};

#[test]
fn killing_controller_before_or_after_ack_persistence_never_replays_the_send() {
    for persist_ack in [false, true] {
        let home = CounterHome::new();
        let mut provider = Fixture::spawn(&home, 42);
        let mut controller = Controller::spawn(&home);
        let sent = dispatch(&mut controller, &mut provider, "plain");
        let event = ack(&mut controller, &mut provider);
        if persist_ack {
            persist(&mut controller, &event);
        }
        assert_eq!(
            controller.state()["raw_events"].as_array().unwrap().len(),
            usize::from(persist_ack)
        );
        controller.kill();
        provider.no_event();
        provider.send("release before_effect");
        provider.barrier("after_effect");
        assert_eq!(home.value(), 1);
        for _ in 0..2 {
            let mut restarted = Controller::spawn(&home);
            let state = restarted.state();
            assert_eq!(state["outcome"], "unknown");
            assert_eq!(state["command_id"], "9");
            assert_eq!(
                state["raw_events"].as_array().unwrap().len(),
                usize::from(persist_ack)
            );
            if persist_ack {
                assert_eq!(state["run_id"], event["run_id"]);
            } else {
                assert!(state["run_id"].is_null());
            }
            restarted.no_command();
            provider.no_event();
            assert_eq!(home.value(), 1);
            restarted.finish();
        }
        assert_eq!(sent, ["submit 9 plain"]);
    }
}

#[test]
fn only_persisted_terminal_evidence_survives_restart_as_success() {
    for persist_terminal in [false, true] {
        let home = CounterHome::new();
        let mut provider = Fixture::spawn(&home, 42);
        let mut controller = Controller::spawn(&home);
        dispatch(&mut controller, &mut provider, "plain");
        let ack = ack(&mut controller, &mut provider);
        persist(&mut controller, &ack);
        provider.send("release before_effect");
        provider.barrier("after_effect");
        provider.send("release after_effect");
        let result = receive(&mut controller, &provider);
        persist(&mut controller, &result);
        provider.barrier("before_terminal");
        provider.send("release before_terminal");
        let completed = receive(&mut controller, &provider);
        assert_eq!(completed["outcome"], "succeeded");
        if persist_terminal {
            persist(&mut controller, &completed);
        }
        controller.kill();
        let mut restarted = Controller::spawn(&home);
        assert_eq!(
            restarted.state()["outcome"],
            if persist_terminal {
                "succeeded"
            } else {
                "unknown"
            }
        );
        restarted.no_command();
        provider.no_event();
        assert_eq!(home.value(), 1);
        restarted.finish();
    }
}

#[test]
fn effect_received_or_persisted_stays_unknown_without_terminal_evidence() {
    for persist_result in [false, true] {
        let home = CounterHome::new();
        let mut provider = Fixture::spawn(&home, 42);
        let mut controller = Controller::spawn(&home);
        dispatch(&mut controller, &mut provider, "plain");
        let receipt = ack(&mut controller, &mut provider);
        persist(&mut controller, &receipt);
        provider.send("release before_effect");
        provider.barrier("after_effect");
        provider.send("release after_effect");
        let result = receive(&mut controller, &provider);
        assert_eq!(result["counter"], 1);
        provider.barrier("before_terminal");
        if persist_result {
            persist(&mut controller, &result);
        }
        controller.kill();
        let mut restarted = Controller::spawn(&home);
        assert_eq!(restarted.state()["outcome"], "unknown");
        assert_eq!(
            restarted.state()["raw_events"].as_array().unwrap().len(),
            if persist_result { 2 } else { 1 }
        );
        restarted.no_command();
        provider.no_event();
        assert_eq!(home.value(), 1);
        restarted.finish();
    }
}

#[test]
fn reconnected_controller_observes_the_surviving_provider_without_reinvocation() {
    let home = CounterHome::new();
    let mut provider = Fixture::spawn(&home, 42);
    let mut controller = Controller::spawn(&home);
    let sent = dispatch(&mut controller, &mut provider, "plain");
    let receipt = ack(&mut controller, &mut provider);
    persist(&mut controller, &receipt);
    controller.kill();
    provider.send("release before_effect");
    provider.barrier("after_effect");
    assert_eq!(home.value(), 1);
    let mut restarted = Controller::spawn(&home);
    assert_eq!(restarted.state()["outcome"], "unknown");
    restarted.no_command();
    provider.send("release after_effect");
    let result = receive(&mut restarted, &provider);
    persist(&mut restarted, &result);
    provider.barrier("before_terminal");
    provider.send("release before_terminal");
    let terminal = receive(&mut restarted, &provider);
    persist(&mut restarted, &terminal);
    assert_eq!(restarted.state()["outcome"], "succeeded");
    assert_eq!(home.value(), 1);
    assert_eq!(sent, ["submit 9 plain"]);
    restarted.finish();
    provider.send("quit");
    assert!(provider.wait().success());
}
