use markhor_contract::adapter::AdapterEvent;
use markhor_contract::run_end::RunNotice;
use serde_json::Value;

use crate::wire::text_at;

/* like Zeron: say so at 3, stop trusting past 8 */
const NOTICE_AT: u64 = 3;
const LIVENESS_LIMIT: u64 = 8;

fn attempt(body: &Value) -> u64 {
    body["attempt"].as_u64().unwrap_or(1)
}

/* one notice per turn, once retries pile up */
pub fn retry_notice(body: &Value, noticed: &mut bool) -> Option<AdapterEvent> {
    let attempt = attempt(body);

    if *noticed || attempt < NOTICE_AT {
        return None;
    }

    *noticed = true;

    let of = body["maxAttempts"]
        .as_u64()
        .map(|max| format!(" of {max}"))
        .unwrap_or_default();
    let cause = match text_at(body, "/errorMessage") {
        "" => String::new(),
        error => format!(": {error}"),
    };

    Some(AdapterEvent::Notice(RunNotice::retrying(format!(
        "pi is retrying after a provider error (attempt {attempt}{of}){cause}"
    ))))
}

/* past the limit retries are not liveness */
fn endless_retry(kind: &str, body: &Value) -> bool {
    kind == "auto_retry_start" && attempt(body) > LIVENESS_LIMIT
}

/* once past the limit only auto_retry_end ends the storm */
pub fn storm_after(storm: bool, kind: &str, body: &Value) -> bool {
    match kind {
        "auto_retry_end" => false,
        _ => storm || endless_retry(kind, body),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_notice_waits_for_the_third_attempt_and_shows_once() {
        let mut noticed = false;
        let second = json!({ "attempt": 2, "maxAttempts": 5 });
        let third = json!({ "attempt": 3, "maxAttempts": 5, "errorMessage": "529 overloaded" });

        assert_eq!(retry_notice(&second, &mut noticed), None);
        assert_eq!(
            retry_notice(&third, &mut noticed),
            Some(AdapterEvent::Notice(RunNotice::retrying(
                "pi is retrying after a provider error (attempt 3 of 5): 529 overloaded"
            )))
        );
        assert_eq!(retry_notice(&third, &mut noticed), None);
        assert!(!endless_retry("auto_retry_start", &third));
        assert!(endless_retry("auto_retry_start", &json!({ "attempt": 9 })));
    }
}
