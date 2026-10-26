use serde_json::{Value, json};

/* a runaway tool result must not fill memory before the server caps it */
pub const OUTPUT_CAP: usize = 1024 * 1024;

fn text_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

/* cut on a char boundary and say so */
pub fn cap_text(text: &str, cap: usize) -> String {
    if text.len() <= cap {
        return text.to_owned();
    }

    let mut end = cap;

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    format!("{}\n… [truncated]", &text[..end])
}

/* only text blocks; images and audio render as nothing */
pub fn content_block_text(block: &Value) -> Option<&str> {
    (block.get("type").and_then(Value::as_str) == Some("text"))
        .then(|| block.get("text").and_then(Value::as_str))
        .flatten()
}

fn raw_text(update: &Value, keys: &[&str]) -> Option<String> {
    let raw = update.get("rawInput").filter(|raw| raw.is_object())?;

    keys.iter()
        .filter_map(|key| raw.get(key).and_then(Value::as_str))
        .find(|text| !text.is_empty())
        .map(str::to_owned)
}

fn first_location(update: &Value) -> Option<String> {
    let path = update.get("locations")?.as_array()?.first()?.get("path")?;

    path.as_str()
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
}

/* "Read File" style labels say nothing about the call */
fn real_title(update: &Value) -> Option<&str> {
    let title = text_field(update, "title").trim();
    let placeholder = matches!(
        title,
        "" | "grep" | "Find" | "Terminal" | "Read File" | "Edit File" | "Delete File"
    );

    (!placeholder).then_some(title)
}

fn path_of(update: &Value) -> String {
    raw_text(update, &["path", "file_path", "filePath"])
        .or_else(|| first_location(update))
        .or_else(|| diff_of(update).map(|(path, _)| path))
        .unwrap_or_default()
}

/* the names and input keys the transcript already groups by */
pub fn tool_name_and_input(update: &Value) -> (String, String) {
    let kind = update
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("other");
    let title = real_title(update).unwrap_or("");
    let diff = diff_of(update).is_some();

    match kind {
        "execute" => {
            let command = raw_text(update, &["command"]).unwrap_or_else(|| title.to_owned());

            ("Bash".to_owned(), json!({ "command": command }).to_string())
        }
        "read" => {
            let path = path_of(update);

            ("Read".to_owned(), json!({ "file_path": path }).to_string())
        }
        "edit" | "delete" | "move" => {
            let path = path_of(update);

            ("Edit".to_owned(), json!({ "file_path": path }).to_string())
        }
        "search" => {
            let pattern = raw_text(update, &["pattern", "query", "globPattern"])
                .unwrap_or_else(|| title.to_owned());

            ("Grep".to_owned(), json!({ "pattern": pattern }).to_string())
        }
        "fetch" => match raw_text(update, &["url"]) {
            Some(url) => ("WebFetch".to_owned(), json!({ "url": url }).to_string()),
            None => {
                let query =
                    raw_text(update, &["query", "searchTerm"]).unwrap_or_else(|| title.to_owned());

                (
                    "WebSearch".to_owned(),
                    json!({ "query": query }).to_string(),
                )
            }
        },
        _ if diff => {
            let path = path_of(update);

            ("Edit".to_owned(), json!({ "file_path": path }).to_string())
        }
        _ => (other_name(kind, title), other_input(update)),
    }
}

fn other_name(kind: &str, title: &str) -> String {
    match title.is_empty() {
        true => kind.to_owned(),
        false => title.chars().take(120).collect(),
    }
}

fn other_input(update: &Value) -> String {
    match update.get("rawInput").filter(|raw| !raw.is_null()) {
        Some(raw) => cap_text(&raw.to_string(), OUTPUT_CAP),
        None => String::new(),
    }
}

/* the first diff block: (path, new text) */
pub fn diff_of(update: &Value) -> Option<(String, String)> {
    let diff = update
        .get("content")?
        .as_array()?
        .iter()
        .find(|part| part.get("type").and_then(Value::as_str) == Some("diff"))?;
    let path = text_field(diff, "path");

    (!path.is_empty()).then(|| (path.to_owned(), text_field(diff, "newText").to_owned()))
}

/* text parts joined, then a diff note; empty when there is none */
pub fn tool_output(update: &Value) -> String {
    let Some(parts) = update.get("content").and_then(Value::as_array) else {
        return String::new();
    };
    let mut pieces: Vec<String> = parts
        .iter()
        .filter(|part| part.get("type").and_then(Value::as_str) == Some("content"))
        .filter_map(|part| content_block_text(part.get("content")?))
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .collect();

    if let Some((path, new_text)) = diff_of(update) {
        pieces.push(format!("[diff] {path}\n{new_text}"));
    }

    cap_text(&pieces.join("\n"), OUTPUT_CAP)
}

#[cfg(test)]
#[path = "acp-tool-tests.rs"]
mod tests;
