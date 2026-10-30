use markhor_contract::usage_limits::{
    LimitWindow, ObservedLimits, rfc3339_from_unix, used_fraction,
};
use serde_json::Value;

const DEFAULT_BUCKET: &str = "codex";

/* account/rateLimits/updated: a sparse RateLimitSnapshot */
pub fn updated_limits(params: &Value) -> Option<ObservedLimits> {
    let limits = snapshot_limits(DEFAULT_BUCKET, params.get("rateLimits")?);

    (!limits.windows.is_empty() || limits.plan.is_some()).then_some(limits)
}

/* account/read result plus account/rateLimits/read result */
pub fn probed_limits(account: &Value, read: &Value) -> ObservedLimits {
    let buckets: Vec<(&str, &Value)> =
        match read.get("rateLimitsByLimitId").and_then(Value::as_object) {
            Some(all) if !all.is_empty() => all.iter().map(|(id, s)| (id.as_str(), s)).collect(),
            _ => read
                .get("rateLimits")
                .map(|snapshot| (DEFAULT_BUCKET, snapshot))
                .into_iter()
                .collect(),
        };
    let mut windows = Vec::new();
    let mut plan = known_plan(account.pointer("/account/planType"));

    for (bucket, snapshot) in buckets {
        let limits = snapshot_limits(bucket, snapshot);

        windows.extend(limits.windows);
        plan = plan.or(limits.plan);
    }

    ObservedLimits { windows, plan }
}

fn snapshot_limits(fallback: &str, snapshot: &Value) -> ObservedLimits {
    let bucket = snapshot
        .get("limitId")
        .and_then(Value::as_str)
        .unwrap_or(fallback);
    let name = snapshot
        .get("limitName")
        .and_then(Value::as_str)
        .filter(|_| bucket != DEFAULT_BUCKET);
    let windows = ["primary", "secondary"]
        .into_iter()
        .filter_map(|slot| window(bucket, name, slot, snapshot.get(slot)?))
        .collect();

    ObservedLimits {
        windows,
        plan: known_plan(snapshot.get("planType")),
    }
}

/* resetsAt read as Unix seconds */
fn window(bucket: &str, name: Option<&str>, slot: &str, reading: &Value) -> Option<LimitWindow> {
    let percent = reading.get("usedPercent")?.as_f64()?;
    let duration = reading
        .get("windowDurationMins")
        .and_then(Value::as_i64)
        .map_or_else(|| slot.to_owned(), duration_label);

    Some(LimitWindow {
        id: format!("{bucket}:{slot}"),
        label: name.map_or_else(|| duration.clone(), |name| format!("{name} {duration}")),
        used_fraction: used_fraction(percent / 100.0),
        resets_at: reading
            .get("resetsAt")
            .and_then(Value::as_i64)
            .and_then(rfc3339_from_unix),
    })
}

fn duration_label(minutes: i64) -> String {
    match minutes {
        300 => "5-hour".to_owned(),
        10_080 => "Weekly".to_owned(),
        m if m > 0 && m % 1_440 == 0 => format!("{}-day", m / 1_440),
        m if m > 0 && m % 60 == 0 => format!("{}-hour", m / 60),
        m => format!("{m}-minute"),
    }
}

fn known_plan(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|plan| *plan != "unknown")
        .map(str::to_owned)
}

#[cfg(test)]
#[path = "rate-limits-tests.rs"]
mod tests;
