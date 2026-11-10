use markhor_contract::context_window::is_compact_command;
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use serde_json::Value;

use crate::rfc3339::unix_seconds;
use crate::rpc_error::RpcError;
use crate::wire::text_at;

const CLOCK_SLACK_SECS: i64 = 5;
const TEXT_LIMIT: usize = 64 * 1024;

#[path = "reconcile-compaction.rs"]
mod compaction;

pub fn judge(outcome: Result<Value, RpcError>, request: &ReconcileRequest) -> Reconciled {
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
    let run_id = request.run_id.to_string();

    if let Some(turn) = turns.iter().find(|turn| sent_with_id(turn, &run_id)) {
        return verdict(turn, "", &request.shown_text);
    }

    if is_compact_command(&request.prompt) {
        return compaction::since(turns, dispatched, &request.dispatched_at);
    }

    let ours: Vec<&Value> = turns
        .iter()
        .filter(|turn| legacy(turn) && asked(turn, &request.prompt))
        .collect();

    let in_window: Vec<&&Value> = ours
        .iter()
        .filter(|turn| started_at(turn).is_some_and(|at| at >= cutoff))
        .collect();
    let untimed = ours
        .iter()
        .filter(|turn| started_at(turn).is_none())
        .count();

    if untimed > 0 {
        return unknown("matching prompt has no readable start time");
    }

    match in_window.as_slice() {
        [turn] => verdict(turn, "", &request.shown_text),
        [] => Reconciled::NotStarted {
            evidence: "prompt not in codex history since dispatch".to_owned(),
        },
        _ => unknown("prompt appears more than once since dispatch"),
    }
}

/* bare "not found" cannot prove thread absence */
fn read_failed(error: &RpcError, request: &ReconcileRequest) -> Reconciled {
    if error.thread_missing() && !request.history_expected() {
        return Reconciled::NotStarted {
            evidence: format!("codex has no such thread: {error}"),
        };
    }

    unknown(&format!("codex could not read the thread: {error}"))
}

fn verdict(turn: &Value, note: &str, shown: &str) -> Reconciled {
    let id = text_at(turn, "/id");
    let status = text_at(turn, "/status");

    match status {
        "completed" => Reconciled::Completed {
            evidence: format!("codex turn {id} completed{note}"),
            text: agent_text(turn, shown),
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
                text: None,
            }
        }
        _ => unknown(&format!("codex turn {id} is {status:?}{note}")),
    }
}

fn legacy(turn: &Value) -> bool {
    items(turn)
        .filter(|item| text_at(item, "/type") == "userMessage")
        .all(|item| item.get("clientId").is_none_or(Value::is_null))
}

fn sent_with_id(turn: &Value, run_id: &str) -> bool {
    items(turn)
        .any(|item| text_at(item, "/type") == "userMessage" && text_at(item, "/clientId") == run_id)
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

fn agent_text(turn: &Value, shown: &str) -> Option<String> {
    let all: String = items(turn)
        .filter(|item| text_at(item, "/type") == "agentMessage")
        .map(|item| text_at(item, "/text"))
        .collect();
    let unseen = all.strip_prefix(shown).unwrap_or(&all);
    let mut text = clip(unseen);

    if text.len() < unseen.len() {
        text.push('…');
    }

    (!text.is_empty()).then_some(text)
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
#[path = "reconcile-shown-tests.rs"]
mod shown_tests;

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
