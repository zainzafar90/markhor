use std::time::Duration;

use serde_json::Value;

/* Node's TIMEOUT_MAX; beyond it fires at 1 ms */
const NODE_TIMEOUT_MAX_MS: f64 = 2_147_483_647.0;

/* pi's `if (opts?.timeout) setTimeout(.., timeout)` */
pub fn dialog_timeout(value: &Value) -> Option<Duration> {
    let delay = match value {
        Value::Null | Value::Bool(false) => return None,
        Value::Bool(true) => f64::NAN,
        Value::Number(number) => number.as_f64().unwrap_or(f64::NAN),
        Value::String(text) if text.is_empty() => return None,
        Value::String(text) => js_number(text),
        Value::Array(_) | Value::Object(_) => f64::NAN,
    };

    if delay == 0.0 && !matches!(value, Value::String(_)) {
        return None;
    }

    match (1.0..=NODE_TIMEOUT_MAX_MS).contains(&delay) {
        true => Some(Duration::from_secs_f64(delay.trunc() / 1000.0)),
        false => Some(Duration::from_millis(1)),
    }
}

/* JS Number(text); infinities read as NaN, same delay */
fn js_number(text: &str) -> f64 {
    let trimmed =
        text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{FEFF}');

    if trimmed.is_empty() {
        return 0.0;
    }

    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        let head = trimmed.get(..2).map(str::to_ascii_lowercase);

        if head.as_deref() == Some(prefix) {
            return u128::from_str_radix(&trimmed[2..], radix).map_or(f64::NAN, |n| n as f64);
        }
    }

    if trimmed
        .chars()
        .any(|c| c.is_ascii_alphabetic() && !matches!(c, 'e' | 'E'))
    {
        return f64::NAN;
    }

    trimmed.parse().unwrap_or(f64::NAN)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn ms(value: f64) -> Option<Duration> {
        Some(Duration::from_secs_f64(value / 1000.0))
    }

    #[test]
    fn falsy_timeouts_set_no_timer_like_pi() {
        for value in [
            json!(null),
            json!(0),
            json!(0.0),
            json!(-0.0),
            json!(false),
            json!(""),
        ] {
            assert_eq!(dialog_timeout(&value), None, "{value}");
        }
    }

    #[test]
    fn truthy_timeouts_truncate_and_clamp_like_node_set_timeout() {
        assert_eq!(dialog_timeout(&json!(1500)), ms(1500.0));
        assert_eq!(dialog_timeout(&json!(1.5)), ms(1.0));
        assert_eq!(dialog_timeout(&json!(1500.9)), ms(1500.0));
        assert_eq!(dialog_timeout(&json!("2.99")), ms(2.0));
        assert_eq!(dialog_timeout(&json!(" 250 ")), ms(250.0));
        assert_eq!(dialog_timeout(&json!("0x10")), ms(16.0));
        assert_eq!(
            dialog_timeout(&json!(2_147_483_647u64)),
            ms(2_147_483_647.0)
        );

        for value in [
            json!(-1),
            json!(0.5),
            json!(-0.5),
            json!(2_147_483_648u64),
            json!(true),
            json!("0"),
            json!("soon"),
            json!("0xg"),
            json!({}),
        ] {
            assert_eq!(dialog_timeout(&value), ms(1.0), "{value}");
        }
    }
}
