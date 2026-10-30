use markhor_contract::usage_limits::LimitWindow;

use super::*;

fn window(id: &str, fraction: Option<f64>) -> LimitWindow {
    LimitWindow {
        id: id.to_owned(),
        label: id.to_owned(),
        used_fraction: fraction,
        resets_at: None,
    }
}

fn observed(windows: Vec<LimitWindow>, plan: Option<&str>) -> ObservedLimits {
    ObservedLimits {
        windows,
        plan: plan.map(str::to_owned),
    }
}

#[test]
fn a_sparse_update_replaces_only_what_it_carries() {
    let first = merge_limits(
        None,
        observed(
            vec![window("primary", Some(0.4)), window("secondary", Some(0.1))],
            Some("pro"),
        ),
        (Harness::Codex, None),
        "t1",
    );
    let second = merge_limits(
        Some(&first),
        observed(vec![window("primary", Some(0.5))], None),
        (Harness::Codex, None),
        "t2",
    );

    assert_eq!(
        second.windows,
        [window("primary", Some(0.5)), window("secondary", Some(0.1))]
    );
    assert_eq!(second.plan.as_deref(), Some("pro"));
    assert_eq!(second.observed_at, "t2");
}

#[test]
fn unchanged_readings_wait_out_the_quiet_minute() {
    let stored = merge_limits(
        None,
        observed(vec![window("five_hour", Some(0.2))], None),
        (Harness::Claude, None),
        "t1",
    );
    let same = UsageLimits {
        observed_at: "t2".to_owned(),
        ..stored.clone()
    };
    let moved = UsageLimits {
        windows: vec![window("five_hour", Some(0.3))],
        ..same.clone()
    };

    assert!(should_journal(None, &same));
    assert!(!should_journal(Some((&stored, 5.0)), &same));
    assert!(should_journal(Some((&stored, 61.0)), &same));
    assert!(should_journal(Some((&stored, 5.0)), &moved));
}
