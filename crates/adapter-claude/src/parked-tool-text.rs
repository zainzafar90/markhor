use serde_json::Value;

const MAX_DETAIL: usize = 120;

/* first of these present names the target */
const DETAIL_KEYS: [&str; 5] = ["command", "file_path", "path", "pattern", "url"];

/* one line, never the whole input */
pub fn parked_tool_text(name: &str, input: &Value) -> String {
    let detail = DETAIL_KEYS
        .iter()
        .find_map(|key| input.get(key).and_then(Value::as_str))
        .map(one_line)
        .filter(|detail| !detail.is_empty());

    match detail {
        Some(detail) => format!("Used {name}: {detail}"),
        None => format!("Used {name}"),
    }
}

fn one_line(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");

    match joined.chars().count() > MAX_DETAIL {
        true => format!("{}…", joined.chars().take(MAX_DETAIL).collect::<String>()),
        false => joined,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_known_target_is_named_on_one_line() {
        let input = json!({ "command": "ls\n  -la", "description": "list" });

        assert_eq!(parked_tool_text("Bash", &input), "Used Bash: ls -la");
    }

    #[test]
    fn no_target_leaves_just_the_tool_name() {
        assert_eq!(parked_tool_text("Task", &json!({ "x": 1 })), "Used Task");
        assert_eq!(parked_tool_text("Task", &Value::Null), "Used Task");
    }

    #[test]
    fn a_long_target_is_cut_on_a_character_boundary() {
        let input = json!({ "command": "é".repeat(500) });
        let text = parked_tool_text("Bash", &input);

        assert_eq!(text.chars().count(), "Used Bash: ".len() + MAX_DETAIL + 1);
        assert!(text.ends_with('…'));
    }
}
