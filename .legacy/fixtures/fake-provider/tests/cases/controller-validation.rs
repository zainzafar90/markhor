use std::fs;
use std::process::Stdio;

use serde_json::json;

use crate::support::controller::Controller;
use crate::support::controller_scenario::{ack, dispatch, persist, receive};
use crate::support::{CounterHome, Fixture, wait_for_exit};

#[test]
fn diagnostic_and_wrong_native_identities_cannot_advance_durable_state() {
    for wrong in ["diagnostic", "command", "run"] {
        let home = CounterHome::new();
        let mut provider = Fixture::spawn(&home, 42);
        let mut controller = Controller::spawn(&home);
        dispatch(&mut controller, &mut provider, "plain");
        let receipt = ack(&mut controller, &mut provider);
        persist(&mut controller, &receipt);
        let before = controller.state();
        let mut event = json!({"type":"fake.side_effect_result", "command_id":"9", "run_id":receipt["run_id"], "counter":1});
        match wrong {
            "diagnostic" => event = json!({"type":"fixture.barrier", "name":"after_effect"}),
            "command" => event["command_id"] = "10".into(),
            "run" => event["run_id"] = "0".into(),
            _ => unreachable!(),
        }
        controller.send(&format!("event {event}"));
        assert_eq!(controller.wait().code(), Some(2));
        assert_eq!(controller.state(), before);
        provider.no_event();
        assert_eq!(home.value(), 0);
    }
}

#[test]
fn resolved_approval_must_match_the_persisted_stdout_request() {
    let home = CounterHome::new();
    let mut provider = Fixture::spawn(&home, 42);
    let mut controller = Controller::spawn(&home);
    dispatch(&mut controller, &mut provider, "approval");
    provider.send("release before_accept");
    provider.barrier("before_ack");
    provider.send("release before_ack");
    let receipt = receive(&mut controller, &provider);
    persist(&mut controller, &receipt);
    let request = receive(&mut controller, &provider);
    persist(&mut controller, &request);
    provider.barrier("approval");
    provider.send(&format!(
        "approve {}",
        request["request_id"].as_str().unwrap()
    ));
    let raw = provider.event();
    let mut resolved: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(resolved["request_id"], request["request_id"]);
    provider.barrier("before_effect");
    let before = controller.state();
    resolved["request_id"] = "0".into();
    controller.send(&format!("event {resolved}"));
    assert_eq!(controller.wait().code(), Some(2));
    assert_eq!(controller.state(), before);
    assert_eq!(home.value(), 0);
}

#[test]
fn corrupt_state_is_not_reset_and_concurrent_controllers_are_rejected() {
    let home = CounterHome::new();
    let mut controller = Controller::spawn(&home);
    let mut concurrent = Controller::command(&home)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for_exit(&mut concurrent);
    let rejected = concurrent.wait_with_output().unwrap();
    assert_eq!(rejected.status.code(), Some(2));
    assert!(rejected.stdout.is_empty());
    assert!(
        String::from_utf8(rejected.stderr)
            .unwrap()
            .contains("controller ownership")
    );
    controller.finish();
    for corrupt in ["", "{\"version\":", "{\"version\":999}"] {
        fs::write(home.directory.join("controller-state"), corrupt).unwrap();
        let mut child = Controller::command(&home)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        wait_for_exit(&mut child);
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert_eq!(
            fs::read_to_string(home.directory.join("controller-state")).unwrap(),
            corrupt
        );
    }
}
