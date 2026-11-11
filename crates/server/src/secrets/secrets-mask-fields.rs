use markhor_contract::subagent_update::SubagentUpdate;
use serde_json::Value;

use crate::secrets::mask_stream::SecretMask;

/* each value plus its JSON-escaped form */
pub fn with_json_forms(hidden: &[String]) -> Vec<String> {
    let escaped = hidden.iter().filter_map(|value| {
        let quoted = Value::from(value.as_str()).to_string();
        let inner = &quoted[1..quoted.len() - 1];

        (inner != value).then(|| inner.to_owned())
    });

    hidden.iter().cloned().chain(escaped).collect()
}

/* adapters squash whitespace in one-line previews */
fn with_squashed_forms(hidden: &[String]) -> Vec<String> {
    let squashed = hidden.iter().filter_map(|value| {
        let one_line = value.split_whitespace().collect::<Vec<_>>().join(" ");

        (one_line != *value).then_some(one_line)
    });

    hidden.iter().cloned().chain(squashed).collect()
}

/* acp strips control characters except newline */
fn with_stripped_forms(hidden: &[String]) -> Vec<String> {
    let stripped = hidden.iter().filter_map(|value| {
        let clean: String = value
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .collect();

        (clean != *value).then_some(clean)
    });

    hidden.iter().cloned().chain(stripped).collect()
}

/* every form agent output may show */
pub fn agent_secrets(hidden: &[String]) -> SecretMask {
    let forms = with_squashed_forms(&with_stripped_forms(hidden));

    SecretMask::new(&with_json_forms(&forms), 1)
}

pub fn mask_in(mask: &SecretMask, text: &mut String) {
    *text = mask.whole(text);
}

/* the endings adapters leave on cut text */
const CLIP_MARKS: [&str; 3] = ["\n… [truncated]", "\n[output cut]", "…"];

/* streamed output never ends in a bare ellipsis */
pub(crate) const STREAM_MARKS: [&str; 2] = [CLIP_MARKS[0], CLIP_MARKS[1]];

/* a cut stderr line inside the text */
const LINE_CUT: &str = "…\n";

fn end_cut(text: &str, marks: &[&str]) -> Option<usize> {
    marks
        .iter()
        .find_map(|mark| text.strip_suffix(mark))
        .map(str::len)
}

/* a secret start at any cut is masked */
pub fn mask_clipped(mask: &SecretMask, text: &mut String) {
    let mut cuts: Vec<usize> = text.match_indices(LINE_CUT).map(|(at, _)| at).collect();

    cuts.extend(end_cut(text, &CLIP_MARKS));
    *text = mask.clipped_at(text, &cuts);
}

pub fn mask_subagent(mask: &SecretMask, update: &mut SubagentUpdate) {
    mask_clipped(mask, &mut update.description);
    update
        .summary
        .iter_mut()
        .for_each(|text| mask_clipped(mask, text));
    update
        .last_tool
        .iter_mut()
        .for_each(|text| mask_clipped(mask, text));
}

/* decoded strings first, so escapes cannot hide */
pub fn mask_json_text(mask: &SecretMask, text: &str) -> String {
    let (mut masked, outer) = match serde_json::from_str::<Value>(text) {
        Ok(mut value) => match mask_value(mask, &mut value) {
            true => (value.to_string(), mask.clone()),
            false => (text.to_owned(), mask.clone()),
        },
        Err(_) => (text.to_owned(), escaped_again(mask)),
    };

    mask_clipped(&outer, &mut masked);

    masked
}

/* unparsed JSON may hold JSON-encoded strings */
fn escaped_again(mask: &SecretMask) -> SecretMask {
    mask.joined(&SecretMask::new(&with_json_forms(&mask.forms()), 1))
}

fn mask_value(mask: &SecretMask, value: &mut Value) -> bool {
    match value {
        Value::String(text) => changed(mask, text),
        Value::Array(items) => items
            .iter_mut()
            .fold(false, |seen, item| mask_value(mask, item) | seen),
        Value::Object(map) => {
            let mut seen = false;

            for (mut key, mut item) in std::mem::take(map) {
                seen |= mask_value(mask, &mut item) | changed(mask, &mut key);
                map.insert(key, item);
            }

            seen
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => false,
    }
}

fn changed(mask: &SecretMask, text: &mut String) -> bool {
    let before = text.clone();

    mask_clipped(mask, text);

    *text != before
}

#[cfg(test)]
#[path = "secrets-mask-fields-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "secrets-mask-sweep-tests.rs"]
pub(crate) mod sweep;

#[cfg(test)]
#[path = "secrets-mask-leak-tests.rs"]
pub(crate) mod leak;
