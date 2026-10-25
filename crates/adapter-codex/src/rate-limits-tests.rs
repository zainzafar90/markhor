use serde_json::{Value, json};

use super::*;

fn fixture(name: &str) -> Value {
    let text = match name {
        "read" => include_str!("../tests/fixtures/limits/rate-limits-read.json"),
        "account" => include_str!("../tests/fixtures/limits/account-read.json"),
        _ => include_str!("../tests/fixtures/limits/rate-limits-updated.json"),
    };

    serde_json::from_str(text).unwrap()
}

fn rows(limits: &ObservedLimits) -> Vec<(&str, &str, Option<f64>, Option<&str>)> {
    limits
        .windows
        .iter()
        .map(|w| {
            (
                w.id.as_str(),
                w.label.as_str(),
                w.used_fraction,
                w.resets_at.as_deref(),
            )
        })
        .collect()
}

#[test]
fn a_probe_reads_every_bucket_and_prefers_the_account_plan() {
    let limits = probed_limits(&fixture("account"), &fixture("read"));

    assert_eq!(
        rows(&limits),
        [
            (
                "codex:primary",
                "5-hour",
                Some(0.42),
                Some("2026-10-24T12:00:00Z")
            ),
            ("codex:secondary", "Weekly", Some(0.07), None),
            (
                "codex_bengalfox:primary",
                "GPT-5.5 Spark 5-hour",
                Some(1.0),
                Some("2026-10-24T13:00:00Z")
            ),
        ]
    );
    assert_eq!(limits.plan.as_deref(), Some("plus"));
}

#[test]
fn without_buckets_the_single_view_and_its_plan_serve() {
    let mut read = fixture("read");
    read["rateLimitsByLimitId"] = Value::Null;

    let api_key = json!({ "account": { "type": "apiKey" }, "requiresOpenaiAuth": true });
    let limits = probed_limits(&api_key, &read);

    assert_eq!(limits.windows.len(), 2);
    assert_eq!(limits.plan.as_deref(), Some("pro"));
}

#[test]
fn a_sparse_update_keeps_only_what_it_carries() {
    let limits = updated_limits(&fixture("updated")).unwrap();

    assert_eq!(
        rows(&limits),
        [(
            "codex:primary",
            "5-hour",
            Some(0.43),
            Some("2026-10-24T12:00:00Z")
        )]
    );
    assert_eq!(limits.plan, None);
    assert_eq!(updated_limits(&json!({ "rateLimits": {} })), None);
    assert_eq!(updated_limits(&json!({})), None);
}

#[test]
fn odd_durations_get_plain_labels() {
    assert_eq!(duration_label(2_880), "2-day");
    assert_eq!(duration_label(120), "2-hour");
    assert_eq!(duration_label(45), "45-minute");
}
