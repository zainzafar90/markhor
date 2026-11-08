use markhor_contract::context_window::is_compact_command;
use markhor_contract::reconcile::Reconciled;
use serde_json::Value;

use crate::history_read::created;
use crate::payload::error_text;

const MAX_TEXT: usize = 64 * 1024;

/* messages oldest first; since in unix milliseconds */
pub fn judge(messages: &[Value], prompt: &str, since: f64, shown: &str) -> Reconciled {
    let mut matches = Vec::new();

    for (index, message) in messages.iter().enumerate() {
        if !is_prompt(message, prompt) {
            continue;
        }

        let Some(at) = created(message) else {
            return unknown("a matching prompt in OpenCode has no time");
        };

        if at >= since {
            matches.push(index);
        }
    }

    match matches.as_slice() {
        [] if expands_to_other_text(prompt) => {
            unknown("OpenCode may have expanded the slash command into other text")
        }
        [] => Reconciled::NotStarted {
            evidence: "OpenCode never received the prompt".to_owned(),
        },
        [index] => after_prompt(&messages[index + 1..], shown),
        many => unknown(&format!(
            "the prompt appears {} times in OpenCode since dispatch",
            many.len()
        )),
    }
}

/* a command turn stores the template, not what was typed */
fn expands_to_other_text(prompt: &str) -> bool {
    prompt.trim_start().starts_with('/') && !is_compact_command(prompt)
}

/* none: no user message carries that id */
pub fn judge_by_id(messages: &[Value], id: &str, shown: &str) -> Option<Reconciled> {
    let index = messages.iter().position(|message| {
        kind(message) == Some("user") && message.get("id").and_then(Value::as_str) == Some(id)
    })?;

    Some(after_prompt(&messages[index + 1..], shown))
}

fn after_prompt(rest: &[Value], shown: &str) -> Reconciled {
    for (index, message) in rest.iter().enumerate() {
        match kind(message) {
            Some("idle") => return idle(message, &rest[..index], shown),
            Some("user") => return unknown("another prompt followed before the turn ended"),
            _ => {}
        }
    }

    match rest.last() {
        None => unknown("OpenCode had not replied to the prompt"),
        Some(last) if is_final_reply(last) => {
            completed("OpenCode's last reply is complete", rest, shown)
        }
        Some(_) => unknown("OpenCode was still working on the turn"),
    }
}

fn idle(message: &Value, turn: &[Value], shown: &str) -> Reconciled {
    let failure = error_text(message.get("error").unwrap_or(&Value::Null))
        .map(|error| format!(": {error:.200}"))
        .unwrap_or_default();

    match message.get("outcome").and_then(Value::as_str) {
        Some("succeeded") => completed("OpenCode finished the turn", turn, shown),
        Some("failed") => Reconciled::Interrupted {
            evidence: format!("OpenCode reports the turn failed{failure}"),
            text: None,
        },
        Some("interrupted") => Reconciled::Interrupted {
            evidence: "OpenCode reports the turn was interrupted".to_owned(),
            text: None,
        },
        _ => unknown("OpenCode ended the turn with an unknown outcome"),
    }
}

/* a tool-call step means more steps follow */
fn is_final_reply(message: &Value) -> bool {
    kind(message) == Some("assistant")
        && message.pointer("/time/completed").is_some()
        && message.get("finish").and_then(Value::as_str) != Some("tool-calls")
        && message.get("error").is_none()
}

fn completed(evidence: &str, turn: &[Value], shown: &str) -> Reconciled {
    let text: String = turn
        .iter()
        .filter(|message| kind(message) == Some("assistant"))
        .filter_map(|message| message.get("content").and_then(Value::as_array))
        .flatten()
        .filter(|item| item.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|item| item.get("text").and_then(Value::as_str))
        .collect();

    let mut text = text.strip_prefix(shown).unwrap_or(&text).to_owned();

    if text.len() > MAX_TEXT {
        let mut end = MAX_TEXT;

        while !text.is_char_boundary(end) {
            end -= 1;
        }

        text.truncate(end);
    }

    Reconciled::Completed {
        evidence: evidence.to_owned(),
        text: Some(text).filter(|text| !text.is_empty()),
    }
}

/* /compact triggers compaction without a user prompt */
fn is_prompt(message: &Value, prompt: &str) -> bool {
    if is_compact_command(prompt) {
        return kind(message) == Some("compaction")
            && message.get("reason").and_then(Value::as_str) == Some("manual");
    }

    kind(message) == Some("user") && message.get("text").and_then(Value::as_str) == Some(prompt)
}

fn kind(message: &Value) -> Option<&str> {
    message.get("type").and_then(Value::as_str)
}

fn unknown(reason: &str) -> Reconciled {
    Reconciled::Unknown {
        reason: reason.to_owned(),
    }
}

#[cfg(test)]
#[path = "history-judge-tests.rs"]
mod tests;
