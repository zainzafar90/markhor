use super::*;

#[test]
fn only_end_turn_completes() {
    assert_eq!(end_for_stop("end_turn").status, TurnEndStatus::Completed);

    for other in ["refusal", "max_tokens", "max_turn_requests", "", "whatever"] {
        assert_ne!(
            end_for_stop(other).status,
            TurnEndStatus::Completed,
            "{other}"
        );
    }
}

#[test]
fn cancelled_is_a_stop_and_the_failures_name_the_agents_reason() {
    assert_eq!(end_for_stop("cancelled"), TurnEnd::interrupted());

    for reason in ["refusal", "max_tokens", "max_turn_requests"] {
        let end = end_for_stop(reason);

        assert_eq!(end.status, TurnEndStatus::Failed);
        assert!(
            end.error.is_some_and(|error| error.contains(reason)),
            "{reason}"
        );
    }
}

#[test]
fn a_signed_out_end_sends_its_reason_before_the_end() {
    let events = TurnEnd::signed_out("Sign in to Hermes").into_events();

    assert_eq!(events.len(), 2);
    assert_eq!(events[0], AdapterEvent::EndReason(EndReason::SignedOut));
    assert!(matches!(events[1], AdapterEvent::Ended { .. }));
}

#[test]
fn a_long_unrecognised_reason_is_cut_with_an_ellipsis() {
    let error = end_for_stop(&"r".repeat(100)).error.unwrap_or_default();

    assert!(error.ends_with('…'), "{error}");
    assert!(error.len() < 160, "{error}");
}
