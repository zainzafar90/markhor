use crate::support::approval::request_approval;
use crate::support::wait_for_exit;
use std::fs;

use crate::support::{CounterHome, Fixture, command};

#[test]
fn approval_is_required_before_the_controlled_effect() {
    let home = CounterHome::new();
    let mut fixture = Fixture::spawn(&home, 42);
    let approval = request_approval(&mut fixture, false);
    let request_id = approval.request_id;
    fixture.no_event();
    assert_eq!(home.value(), 0);
    fixture.send(&format!("approve {request_id}"));
    assert_eq!(
        approval.check(&fixture.event(), "fake.approval_resolved")["approved"],
        true
    );
    fixture.barrier("before_effect");
    fixture.no_event();
    assert_eq!(home.value(), 0);
    fixture.send("release before_effect");
    fixture.barrier("after_effect");
    assert_eq!(home.value(), 1);
    fixture.send("crash");
    assert_eq!(fixture.wait().code(), Some(86));
    assert!(fixture.remaining_events().is_empty());
}

#[test]
fn denied_wrong_and_stale_approvals_do_not_perform_an_effect() {
    for decision in ["denied", "wrong", "stale"] {
        let home = CounterHome::new();
        let mut fixture = Fixture::spawn(&home, 42);
        let approval = request_approval(&mut fixture, false);
        let request_id = approval.request_id;
        match decision {
            "denied" => {
                fixture.send(&format!("deny {request_id}"));
                assert_eq!(
                    approval.check(&fixture.event(), "fake.approval_resolved")["approved"],
                    false
                );
                assert!(fixture.event().contains("\"outcome\":\"denied\""));
                fixture.send("quit");
                assert!(fixture.wait().success());
            }
            "wrong" => {
                fixture.send(&format!("approve {}", request_id.wrapping_add(1)));
                assert_eq!(fixture.wait().code(), Some(2));
            }
            "stale" => {
                fixture.send(&format!("approve {request_id}"));
                assert_eq!(
                    approval.check(&fixture.event(), "fake.approval_resolved")["approved"],
                    true
                );
                fixture.barrier("before_effect");
                fixture.send(&format!("approve {request_id}"));
                assert_eq!(fixture.wait().code(), Some(2));
            }
            _ => unreachable!(),
        }
        assert_eq!(home.value(), 0);
        assert!(fixture.remaining_events().is_empty());
    }
}

#[test]
fn invalid_controls_fail_closed_without_an_effect_or_completion() {
    for invalid in [
        "release after_effect",
        "submit -1 plain",
        "submit 2 plain extra",
    ] {
        let home = CounterHome::new();
        let mut fixture = Fixture::spawn(&home, 0);
        fixture.send(invalid);
        assert_eq!(fixture.wait().code(), Some(2));
        assert_eq!(home.value(), 0);
        assert!(fixture.remaining_events().is_empty());
    }

    let home = CounterHome::new();
    let mut fixture = Fixture::spawn(&home, 0);
    fixture.send("submit 1 plain");
    fixture.barrier("before_accept");
    fixture.send("release after_effect");
    assert_eq!(fixture.wait().code(), Some(2));
    assert_eq!(home.value(), 0);
    assert!(fixture.remaining_events().is_empty());
}

#[test]
fn existing_counter_requires_exclusive_ownership_and_survives_process_death() {
    let home = CounterHome::new();
    let mut owner = Fixture::spawn(&home, 0);
    let mut other = command(&home.counter, 0)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    wait_for_exit(&mut other);
    let rejected = other.wait_with_output().unwrap();
    assert_eq!(rejected.status.code(), Some(2));
    assert!(
        String::from_utf8(rejected.stderr)
            .unwrap()
            .contains("counter ownership")
    );
    assert!(rejected.stdout.is_empty());
    assert!(!owner.kill().success());
    let mut replacement = Fixture::spawn(&home, 0);
    assert_eq!(home.value(), 0);
    replacement.send("quit");
    assert!(replacement.wait().success());
}

#[test]
fn corrupt_and_overflowed_counters_are_never_reset_or_reported_successful() {
    for value in ["corrupt\n", "", "18446744073709551615\n"] {
        let home = CounterHome::new();
        fs::write(&home.counter, value).unwrap();
        let mut child = command(&home.counter, 42)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::Write;
        let _ = child.stdin.take().unwrap().write_all(
            b"submit 1 plain\nrelease before_accept\nrelease before_ack\nrelease before_effect\n",
        );
        wait_for_exit(&mut child);
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(
            !String::from_utf8(output.stdout)
                .unwrap()
                .contains("fake.completed")
        );
        assert_eq!(fs::read_to_string(&home.counter).unwrap(), value);
    }
}

#[test]
fn closing_input_or_quitting_an_unfinished_turn_never_emits_success() {
    use std::io::Write;
    use std::process::Stdio;

    for script in ["submit 1 plain\n", "submit 1 plain\nquit\n"] {
        let home = CounterHome::new();
        let mut child = command(&home.counter, 0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(script.as_bytes())
            .unwrap();
        wait_for_exit(&mut child);
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert_eq!(home.value(), 0);
    }
}
