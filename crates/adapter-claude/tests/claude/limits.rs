use crate::fake_claude::{collect, fake, fast_timeouts};
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::usage_limits::{LimitWindow, ObservedLimits};

fn window(id: &str, label: &str, fraction: f64, resets_at: &str) -> LimitWindow {
    LimitWindow {
        id: id.into(),
        label: label.into(),
        used_fraction: Some(fraction),
        resets_at: Some(resets_at.into()),
    }
}

#[tokio::test]
async fn rate_limit_frames_become_limit_events_and_bare_ones_vanish() {
    let fake = fake("replay", "rate-limit-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let limits: Vec<ObservedLimits> = collect(&mut handle)
        .await
        .into_iter()
        .filter_map(|event| match event {
            AdapterEvent::LimitsObserved(limits) => Some(limits),
            _ => None,
        })
        .collect();

    assert_eq!(
        limits,
        [ObservedLimits {
            windows: vec![
                window("five_hour", "5-hour", 0.31, "2026-10-24T00:00:00Z"),
                window("seven_day", "Weekly", 0.82, "2026-10-24T12:00:00Z"),
            ],
            plan: None,
        }]
    );
}
