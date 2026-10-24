use crate::support::{CounterHome, Fixture};

#[test]
fn lost_acknowledgement_can_continue_to_an_unreported_durable_effect() {
    let home = CounterHome::new();
    let mut fixture = Fixture::spawn(&home, 42);
    fixture.send("submit 7 plain");
    fixture.barrier("before_accept");
    fixture.send("release before_accept");
    fixture.barrier("before_ack");
    fixture.no_event();
    fixture.send("drop_ack");
    fixture.barrier("before_effect");
    fixture.no_event();
    fixture.send("release before_effect");
    fixture.barrier("after_effect");
    assert_eq!(home.value(), 1);
    assert!(!fixture.kill().success());
    assert!(fixture.remaining_events().is_empty());
}

fn reach_barrier(fixture: &mut Fixture, target: &str) {
    fixture.send("submit 7 plain");
    fixture.barrier("before_accept");
    if target == "before_accept" {
        return;
    }

    fixture.send("release before_accept");
    fixture.barrier("before_ack");
    if target == "before_ack" {
        return;
    }

    fixture.send("release before_ack");
    assert!(fixture.event().contains("\"type\":\"fake.ack\""));
    fixture.barrier("before_effect");
    if target == "before_effect" {
        return;
    }

    fixture.send("release before_effect");
    fixture.barrier("after_effect");
    if target == "after_effect" {
        return;
    }

    fixture.send("release after_effect");
    assert!(
        fixture
            .event()
            .contains("\"type\":\"fake.side_effect_result\"")
    );
    fixture.barrier("before_terminal");
    assert_eq!(target, "before_terminal");
}

#[test]
fn every_crash_boundary_has_the_expected_external_effect_and_no_completion() {
    for (barrier, expected_count) in [
        ("before_accept", 0),
        ("before_ack", 0),
        ("before_effect", 0),
        ("after_effect", 1),
        ("before_terminal", 1),
    ] {
        let home = CounterHome::new();
        let mut fixture = Fixture::spawn(&home, 0);
        reach_barrier(&mut fixture, barrier);
        fixture.no_event();
        assert_eq!(home.value(), expected_count, "{barrier}");
        fixture.send("crash");
        assert_eq!(fixture.wait().code(), Some(86));
        assert!(fixture.remaining_events().is_empty(), "{barrier}");
    }
}

#[test]
fn restart_does_no_work_but_a_deliberate_resend_can_repeat_the_effect() {
    let home = CounterHome::new();
    let mut first = Fixture::spawn(&home, 42);
    reach_barrier(&mut first, "after_effect");
    assert_eq!(home.value(), 1);
    assert!(!first.kill().success());
    assert!(first.remaining_events().is_empty());

    let mut restarted = Fixture::spawn(&home, 42);
    restarted.no_event();
    assert_eq!(home.value(), 1);
    reach_barrier(&mut restarted, "after_effect");
    assert_eq!(home.value(), 2);
    restarted.send("release after_effect");
    assert!(restarted.event().contains("\"counter\":2"));
    restarted.barrier("before_terminal");
    restarted.send("release before_terminal");
    assert!(restarted.event().contains("\"outcome\":\"succeeded\""));
    restarted.send("quit");
    assert!(restarted.wait().success());
    assert!(restarted.remaining_events().is_empty());
}
