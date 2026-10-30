use markhor_contract::usage_limits::{
    LimitWindow, ObservedLimits, rfc3339_from_unix, used_fraction,
};
use serde_json::Value;

/* rateLimitType values in Claude Code 2.1.310 */
const LABELS: [(&str, &str); 6] = [
    ("five_hour", "5-hour"),
    ("seven_day", "Weekly"),
    ("seven_day_opus", "Weekly Opus"),
    ("seven_day_sonnet", "Weekly Sonnet"),
    ("seven_day_overage_included", "Weekly, overage included"),
    ("overage", "Overage"),
];

/* None: the frame says nothing measurable */
pub fn observed_limits(frame: &Value) -> Option<ObservedLimits> {
    let info = frame.get("rate_limit_info")?;
    let mut windows: Vec<LimitWindow> = info
        .get("unifiedWindows")
        .and_then(Value::as_object)
        .map(|all| {
            all.iter()
                .filter_map(|(id, reading)| window(id, reading))
                .collect()
        })
        .unwrap_or_default();

    let limiting = info.get("rateLimitType").and_then(Value::as_str);

    if let Some(id) = limiting
        && !windows.iter().any(|known| known.id == id)
    {
        windows.extend(window(id, info));
    }

    (!windows.is_empty()).then_some(ObservedLimits {
        windows,
        plan: None,
    })
}

/* a rejected window names when it resets */
pub fn rejected_reset(frame: &Value) -> Option<String> {
    let info = frame.get("rate_limit_info")?;

    if info.get("status").and_then(Value::as_str) != Some("rejected") {
        return None;
    }

    rfc3339_from_unix(info.get("resetsAt").and_then(Value::as_i64)?)
}

fn window(id: &str, reading: &Value) -> Option<LimitWindow> {
    let fraction = reading
        .get("utilization")
        .and_then(Value::as_f64)
        .and_then(used_fraction);
    let resets_at = reading
        .get("resetsAt")
        .and_then(Value::as_i64)
        .and_then(rfc3339_from_unix);

    if fraction.is_none() && resets_at.is_none() {
        return None;
    }

    let label = LABELS
        .iter()
        .find(|(known, _)| *known == id)
        .map_or(id, |(_, label)| *label);

    Some(LimitWindow {
        id: id.to_owned(),
        label: label.to_owned(),
        used_fraction: fraction,
        resets_at,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn frame(info: Value) -> Value {
        json!({ "type": "rate_limit_event", "rate_limit_info": info, "uuid": "u", "session_id": "s" })
    }

    #[test]
    fn unified_windows_win_and_the_limiting_one_fills_in() {
        let info = json!({
            "status": "allowed_warning", "rateLimitType": "seven_day_opus",
            "utilization": 0.91, "resetsAt": 1_792_843_200,
            "unifiedWindows": {
                "five_hour": { "utilization": 0.3, "resetsAt": 1_792_800_000 },
                "seven_day": { "utilization": 1.2, "resetsAt": 1_793_000_000, "status": "rejected" },
            },
        });
        let limits = observed_limits(&frame(info)).unwrap();
        let summary: Vec<(&str, &str, Option<f64>)> = limits
            .windows
            .iter()
            .map(|w| (w.id.as_str(), w.label.as_str(), w.used_fraction))
            .collect();

        assert_eq!(
            summary,
            [
                ("five_hour", "5-hour", Some(0.3)),
                ("seven_day", "Weekly", Some(1.0)),
                ("seven_day_opus", "Weekly Opus", Some(0.91)),
            ]
        );
        assert_eq!(
            limits.windows[2].resets_at.as_deref(),
            Some("2026-10-24T12:00:00Z")
        );
        assert_eq!(limits.plan, None);
    }

    #[test]
    fn a_bare_status_frame_reports_nothing() {
        let bare = json!({ "status": "allowed", "rateLimitType": "five_hour" });

        assert_eq!(observed_limits(&frame(bare)), None);
        assert_eq!(
            observed_limits(&json!({ "type": "rate_limit_event" })),
            None
        );
    }

    #[test]
    fn unknown_window_names_keep_their_id_as_label() {
        let info =
            json!({ "status": "allowed", "rateLimitType": "seven_day_fable", "utilization": 0.5 });
        let limits = observed_limits(&frame(info)).unwrap();

        assert_eq!(limits.windows[0].label, "seven_day_fable");
        assert_eq!(limits.windows[0].resets_at, None);
    }
}
