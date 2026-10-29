use super::*;

const NOW: i64 = 1_792_918_800_000;

#[test]
fn levels_warn_at_75_and_turn_critical_at_90() {
    assert_eq!(limit_level(Some(0.74)), LimitLevel::Ok);
    assert_eq!(limit_level(Some(0.75)), LimitLevel::Warning);
    assert_eq!(limit_level(Some(0.9)), LimitLevel::Critical);
    assert_eq!(limit_level(None), LimitLevel::Ok);
}

#[test]
fn durations_read_as_the_two_largest_units() {
    assert_eq!(duration_text(30_000), "<1m");
    assert_eq!(duration_text(12 * MINUTE), "12m");
    assert_eq!(duration_text((2 * 60 + 14) * MINUTE), "2h 14m");
    assert_eq!(duration_text((73 * 60 + 5) * MINUTE), "3d 1h");
}

#[test]
fn a_passed_reset_is_flagged_so_an_old_reading_is_not_current() {
    assert_eq!(
        reset_state(Some("2026-10-25T08:00:00Z"), NOW),
        ResetState::Passed
    );
    assert_eq!(reset_state(Some("not a date"), NOW), ResetState::Unknown);
    assert_eq!(reset_state(None, NOW), ResetState::Unknown);
}

#[test]
fn an_unreported_fraction_stays_none_instead_of_reading_as_zero() {
    let window = |fraction, resets_at: Option<&str>| LimitWindow {
        id: "w".into(),
        label: "5-hour".into(),
        used_fraction: fraction,
        resets_at: resets_at.map(str::to_owned),
    };
    let reading = window_view(&window(Some(0.8), Some("2026-10-25T11:00:00Z")), NOW);
    let silent = window_view(&window(None, None), NOW);

    assert_eq!(reading.percent, Some(80));
    assert_eq!(reading.level, LimitLevel::Warning);
    assert_eq!(silent.percent, None);
    assert_eq!(silent.level, LimitLevel::Ok);
}

#[test]
fn reset_text_covers_ahead_passed_and_unknown() {
    assert_eq!(reset_short(&ResetState::Ahead("2h 12m".into())), "2h 12m");
    assert_eq!(reset_short(&ResetState::Passed), "reset");
    assert_eq!(reset_short(&ResetState::Unknown), "—");
}
