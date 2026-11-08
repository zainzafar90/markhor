/* ported from T3 Code (MIT): apps/server/src/provider/CodexMcpElicitation.ts */
use markhor_contract::adapter::ApprovalAnswer;
use serde_json::{Map, Value, json};

const LASTING: [&str; 5] = ["session", "always", "permanent", "forever", "persistent"];
const ONCE: [&str; 4] = ["once", "accept", "approve", "allow"];
const ONCE_TAILS: [&str; 4] = ["", "once", "onceonly", "thistime"];

fn declined() -> Value {
    json!({ "action": "decline" })
}

fn lasting(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();

    LASTING.iter().any(|word| lower.contains(word))
}

fn once_like(option: &str) -> bool {
    let compact: String = option
        .to_ascii_lowercase()
        .chars()
        .filter(|c| !matches!(c, '_' | '-') && !c.is_whitespace())
        .collect();

    ONCE.iter().any(|head| {
        compact
            .strip_prefix(head)
            .is_some_and(|tail| ONCE_TAILS.contains(&tail))
    })
}

fn options(field: &Value) -> Vec<&str> {
    match field.get("oneOf").and_then(Value::as_array) {
        Some(choices) => choices
            .iter()
            .filter_map(|choice| choice.get("const")?.as_str())
            .collect(),
        None => field
            .get("enum")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |values| {
                values.iter().filter_map(Value::as_str).collect()
            }),
    }
}

fn describes_persistence(key: &str, field: &Value) -> bool {
    let said = |name: &str| field.get(name).and_then(Value::as_str).is_some_and(lasting);

    lasting(key) || key.eq_ignore_ascii_case("persist") || said("title") || said("description")
}

fn field_value(key: &str, field: &Value) -> Option<Value> {
    let once = options(field)
        .into_iter()
        .find(|option| once_like(option) && !lasting(option));

    if let Some(option) = once {
        return Some(json!(option));
    }

    if field.get("type").and_then(Value::as_str) == Some("boolean")
        && describes_persistence(key, field)
    {
        return Some(json!(false));
    }

    field
        .get("default")
        .filter(|value| !value.is_null() && one_time(field, value))
        .cloned()
}

/* a choice's default must itself be once-like */
fn one_time(field: &Value, default: &Value) -> bool {
    let Some(text) = default.as_str() else {
        return true;
    };

    !lasting(text) && (options(field).is_empty() || once_like(text))
}

fn form(params: &Value) -> Option<&Value> {
    let mode = params.get("mode").and_then(Value::as_str)?;

    if mode == "url" {
        return None;
    }

    params
        .get("requestedSchema")
        .filter(|schema| schema.is_object())
}

/* one-time accept; lasting grants are never offered */
fn accepted(params: &Value) -> Value {
    let Some(schema) = form(params) else {
        return declined();
    };

    let mut content = Map::new();
    let properties = schema.get("properties").and_then(Value::as_object);

    for (key, field) in properties.into_iter().flatten() {
        if let Some(value) = field_value(key, field) {
            content.insert(key.clone(), value);
        }
    }

    let required = schema.get("required").and_then(Value::as_array);

    if required
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|key| !content.contains_key(key))
    {
        return declined();
    }

    json!({ "action": "accept", "content": content })
}

pub fn answerable(params: &Value) -> bool {
    accepted(params)["action"] == "accept"
}

pub fn reply(params: &Value, answer: ApprovalAnswer) -> Value {
    match answer.allows() {
        true => accepted(params),
        false => declined(),
    }
}

#[cfg(test)]
#[path = "mcp-elicitation-tests.rs"]
mod tests;
