use serde_json::Value;
use zenro_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::rfc3339::unix_seconds;
use crate::wire::text_at;

const CLOCK_SLACK_SECS: i64 = 5;
const TEXT_LIMIT: usize = 64 * 1024;

pub fn judge(outcome: Result<Value, String>, request: &ReconcileRequest) -> Reconciled {
    let result = match outcome {
        Ok(result) => result,
        Err(error) => return read_failed(&error, request),
    };

    let Some(turns) = result.pointer("/thread/turns").and_then(Value::as_array) else {
        return unknown("codex returned no turn history");
    };

    let Some(dispatched) = unix_seconds(&request.dispatched_at) else {
        return unknown("dispatch time is not RFC 3339");
    };

    let cutoff = dispatched - CLOCK_SLACK_SECS;
    let ours: Vec<&Value> = turns
        .iter()
        .filter(|turn| asked(turn, &request.prompt))
        .collect();

    let in_window: Vec<&&Value> = ours
        .iter()
        .filter(|turn| started_at(turn).is_some_and(|at| at >= cutoff))
        .collect();
    let untimed = ours
        .iter()
        .filter(|turn| started_at(turn).is_none())
        .count();

    match (in_window.as_slice(), untimed) {
        ([turn], 0) => return verdict(turn, ""),
        ([], _) => {}
        _ => return unknown("prompt appears more than once since dispatch"),
    }

    match ours.iter().rev().find(|turn| started_at(turn).is_none()) {
        Some(turn) => verdict(turn, "; no start time, latest match used"),
        None => Reconciled::NotStarted {
            evidence: "prompt not in codex history since dispatch".to_owned(),
        },
    }
}

fn read_failed(error: &str, request: &ReconcileRequest) -> Reconciled {
    let lowered = error.to_lowercase();
    let missing = lowered.contains("not found") || lowered.contains("no rollout");

    if missing && !request.resume {
        return Reconciled::NotStarted {
            evidence: format!("codex has no such thread: {error}"),
        };
    }

    unknown(&format!("codex could not read the thread: {error}"))
}

fn verdict(turn: &Value, note: &str) -> Reconciled {
    let id = text_at(turn, "/id");
    let status = text_at(turn, "/status");

    match status {
        "completed" => Reconciled::Completed {
            evidence: format!("codex turn {id} completed{note}"),
            text: agent_text(turn),
        },
        "interrupted" | "failed" => {
            let error = text_at(turn, "/error/message");
            let detail = if error.is_empty() {
                String::new()
            } else {
                format!(": {error}")
            };

            Reconciled::Interrupted {
                evidence: format!("codex turn {id} {status}{detail}{note}"),
            }
        }
        _ => unknown(&format!("codex turn {id} is {status:?}{note}")),
    }
}

fn asked(turn: &Value, prompt: &str) -> bool {
    items(turn)
        .filter(|item| text_at(item, "/type") == "userMessage")
        .filter_map(|item| item.get("content").and_then(Value::as_array))
        .flatten()
        .any(|input| text_at(input, "/type") == "text" && text_at(input, "/text") == prompt)
}

fn started_at(turn: &Value) -> Option<i64> {
    turn.get("startedAt").and_then(Value::as_i64)
}

fn agent_text(turn: &Value) -> Option<String> {
    items(turn)
        .filter(|item| text_at(item, "/type") == "agentMessage")
        .last()
        .map(|item| clip(text_at(item, "/text")))
}

fn items(turn: &Value) -> impl Iterator<Item = &Value> {
    turn.get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn clip(text: &str) -> String {
    let mut end = text.len().min(TEXT_LIMIT);

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text[..end].to_owned()
}

fn unknown(reason: &str) -> Reconciled {
    Reconciled::Unknown {
        reason: reason.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_text_is_clipped_on_a_char_boundary() {
        let text = "é".repeat(TEXT_LIMIT);
        let clipped = clip(&text);

        assert_eq!(clipped.len(), TEXT_LIMIT);
        assert!(clipped.chars().all(|c| c == 'é'));
        assert_eq!(clip("short"), "short");
    }
}
