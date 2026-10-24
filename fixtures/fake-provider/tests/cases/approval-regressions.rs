use serde_json::Value;

use crate::support::approval::request_approval;
use crate::support::{CounterHome, Fixture};

#[test]
fn generic_release_cannot_bypass_a_pending_approval() {
    let home = CounterHome::new();
    let mut fixture = Fixture::spawn(&home, 42);
    request_approval(&mut fixture, false);
    fixture.send("release approval");
    assert_eq!(fixture.wait().code(), Some(2));
    assert_eq!(home.value(), 0);
    assert!(fixture.remaining_events().is_empty());
}

#[test]
fn dropped_ack_stays_absent_through_plain_and_approved_completion() {
    for needs_approval in [false, true] {
        let home = CounterHome::new();
        let mut fixture = Fixture::spawn(&home, 42);
        let mut events: Vec<Value> = Vec::new();
        if needs_approval {
            let pending = request_approval(&mut fixture, true);
            events.push(pending.request.clone());
            fixture.send(&format!("approve {}", pending.request_id));
            events.push(pending.check(&fixture.event(), "fake.approval_resolved"));
        } else {
            fixture.send("submit 9 plain");
            fixture.barrier("before_accept");
            fixture.send("release before_accept");
            fixture.barrier("before_ack");
            fixture.send("drop_ack");
        }
        fixture.barrier("before_effect");
        fixture.no_event();
        assert_eq!(home.value(), 0);
        fixture.send("release before_effect");
        fixture.barrier("after_effect");
        assert_eq!(home.value(), 1);
        fixture.send("release after_effect");
        events.push(serde_json::from_str(&fixture.event()).unwrap());
        fixture.barrier("before_terminal");
        fixture.send("release before_terminal");
        events.push(serde_json::from_str(&fixture.event()).unwrap());
        fixture.send("quit");
        assert!(fixture.wait().success());
        assert!(fixture.remaining_events().is_empty());
        let expected = if needs_approval {
            vec![
                "fake.approval_requested",
                "fake.approval_resolved",
                "fake.side_effect_result",
                "fake.completed",
            ]
        } else {
            vec!["fake.side_effect_result", "fake.completed"]
        };
        assert_eq!(
            events
                .iter()
                .map(|event| event["type"].as_str().unwrap())
                .collect::<Vec<_>>(),
            expected
        );
        for event in &events {
            assert_eq!(event["command_id"], "9");
            assert_eq!(event["run_id"], events[0]["run_id"]);
            if event.get("request_id").is_some() {
                assert_eq!(event["request_id"], events[0]["request_id"]);
            }
        }
        assert_eq!(events[events.len() - 2]["counter"], 1);
        assert_eq!(events.last().unwrap()["outcome"], "succeeded");
    }
}
