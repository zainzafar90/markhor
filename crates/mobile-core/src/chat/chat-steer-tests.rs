use super::*;

fn input<'a>() -> SteerInput<'a> {
    SteerInput {
        run_id: Some("r1"),
        turn_text: Some("build it"),
        can_steer: true,
        stopping: false,
        offline: false,
        staged: 0,
        text: "use staging",
    }
}

fn reason(gate: SteerAvailability) -> String {
    match gate {
        SteerAvailability::Hidden { reason } => reason.unwrap_or_default(),
        SteerAvailability::Off { reason } => reason,
        SteerAvailability::Ready { .. } => String::new(),
    }
}

#[test]
fn a_running_capable_turn_with_text_is_ready_for_that_run() {
    assert_eq!(
        steer_gate(&input()),
        SteerAvailability::Ready {
            run_id: "r1".into()
        }
    );
}

#[test]
fn no_button_without_a_running_turn() {
    let idle = SteerInput {
        run_id: None,
        ..input()
    };

    assert_eq!(
        steer_gate(&idle),
        SteerAvailability::Hidden { reason: None }
    );
}

#[test]
fn after_stop_no_steer_is_offered() {
    let stopping = SteerInput {
        stopping: true,
        ..input()
    };

    assert!(matches!(
        steer_gate(&stopping),
        SteerAvailability::Hidden { .. }
    ));
}

#[test]
fn an_agent_that_cannot_steer_says_why() {
    let blind = SteerInput {
        can_steer: false,
        ..input()
    };

    assert!(reason(steer_gate(&blind)).contains("cannot steer mid-turn"));
}

#[test]
fn staged_offline_compact_and_empty_turn_steer_off() {
    let cases = [
        (
            SteerInput {
                staged: 1,
                ..input()
            },
            "text only",
        ),
        (
            SteerInput {
                offline: true,
                ..input()
            },
            "Offline",
        ),
        (
            SteerInput {
                text: "/compact",
                ..input()
            },
            "own turn",
        ),
        (
            SteerInput {
                turn_text: Some("/compact"),
                ..input()
            },
            "Compacting",
        ),
        (
            SteerInput {
                text: "   ",
                ..input()
            },
            "Type",
        ),
    ];

    for (case, expected) in cases {
        let gate = steer_gate(&case);

        assert!(matches!(gate, SteerAvailability::Off { .. }), "{expected}");
        assert!(reason(gate).contains(expected), "{expected}");
    }
}

#[test]
fn a_pending_ask_makes_send_steer() {
    assert_eq!(default_mode(SendMode::Queue, true), SendMode::Steer);
    assert_eq!(default_mode(SendMode::Queue, false), SendMode::Queue);
}

#[test]
fn queue_mode_always_queues_and_steer_follows_the_gate() {
    let ready = steer_gate(&input());

    let off = steer_gate(&SteerInput {
        staged: 1,
        ..input()
    });

    let hidden = SteerAvailability::Hidden { reason: None };

    assert!(matches!(
        choose_send(&ready, SendMode::Queue),
        SendChoice::Queue
    ));

    assert!(matches!(
        choose_send(&ready, SendMode::Steer),
        SendChoice::Steer
    ));

    assert!(matches!(
        choose_send(&off, SendMode::Steer),
        SendChoice::Blocked(_)
    ));

    assert!(matches!(
        choose_send(&hidden, SendMode::Steer),
        SendChoice::Blocked(_)
    ));

    assert!(matches!(
        choose_send(&hidden, SendMode::Queue),
        SendChoice::Queue
    ));
}

#[test]
fn the_empty_prompt_keeps_the_text_ios_shortens() {
    let empty = SteerInput {
        text: "",
        ..input()
    };

    assert_eq!(
        reason(steer_gate(&empty)),
        "Type what the agent should change."
    );
}
