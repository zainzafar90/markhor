use serde_json::Value;

const SUMMARY_LIMIT: usize = 4096;
const CHANGE_PREVIEW: usize = 400;
const ELLIPSIS: &str = "…";

pub fn approval_summary(tool_name: &str, input: &Value) -> String {
    let preview = match tool_name {
        "Bash" => text_field(input, "command").map(str::to_owned),
        "Edit" => file_change(input, "new_string"),
        "Write" => file_change(input, "content"),
        "ExitPlanMode" => Some("Plan ready".to_owned()),
        _ => None,
    };

    clip(preview.unwrap_or_else(|| input.to_string()), SUMMARY_LIMIT)
}

fn text_field<'a>(input: &'a Value, field: &str) -> Option<&'a str> {
    input.get(field).and_then(Value::as_str)
}

fn file_change(input: &Value, field: &str) -> Option<String> {
    let path = text_field(input, "file_path")?;

    let change = text_field(input, field).unwrap_or_default();

    if change.is_empty() {
        return Some(path.to_owned());
    }

    Some(format!(
        "{path}\n{}",
        clip(change.to_owned(), CHANGE_PREVIEW)
    ))
}

fn clip(mut text: String, limit: usize) -> String {
    if text.len() <= limit {
        return text;
    }

    let mut end = limit - ELLIPSIS.len();

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text.truncate(end);
    text.push_str(ELLIPSIS);
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_plan_approval_reads_plan_ready_not_the_plan_json() {
        let summary = approval_summary("ExitPlanMode", &json!({ "plan": "# Do it\n- a" }));

        assert_eq!(summary, "Plan ready");
    }

    #[test]
    fn bash_shows_the_command() {
        let summary = approval_summary("Bash", &json!({ "command": "touch x", "timeout": 5 }));

        assert_eq!(summary, "touch x");
    }

    #[test]
    fn edits_show_the_path_and_change_start() {
        let edit =
            json!({ "file_path": "/a.rs", "old_string": "x", "new_string": "y".repeat(900) });
        let write = json!({ "file_path": "/b.rs", "content": "fn main() {}" });

        let edit_summary = approval_summary("Edit", &edit);

        assert!(edit_summary.starts_with("/a.rs\nyyy"));
        assert!(edit_summary.len() <= CHANGE_PREVIEW + "/a.rs\n".len());
        assert_eq!(approval_summary("Write", &write), "/b.rs\nfn main() {}");
    }

    #[test]
    fn other_tools_show_compact_json() {
        let summary = approval_summary("WebFetch", &json!({ "url": "https://x.dev" }));

        assert_eq!(summary, r#"{"url":"https://x.dev"}"#);
    }

    #[test]
    fn summaries_stay_within_four_kib_on_char_boundaries() {
        let summary = approval_summary("Bash", &json!({ "command": "é".repeat(5000) }));

        assert!(summary.len() <= SUMMARY_LIMIT);
        assert!(summary.ends_with(ELLIPSIS));
    }
}
