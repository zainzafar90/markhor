use serde_json::Value;

const OLD_KEYS: [&str; 3] = ["old_string", "oldString", "oldText"];
const NEW_KEYS: [&str; 3] = ["new_string", "newString", "newText"];

fn line_count(text: &str) -> u32 {
    u32::try_from(text.lines().count()).unwrap_or(u32::MAX)
}

fn text<'a>(value: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter()
        .find_map(|key| value.get(*key)?.as_str())
        .unwrap_or("")
}

pub fn edit_counts(input: &str, value: Option<&Value>) -> (Option<u32>, Option<u32>) {
    let Some(value) = value else {
        return patch_counts(input);
    };

    if let Some(patch) = value.get("input").or_else(|| value.get("patch")) {
        return patch_counts(patch.as_str().unwrap_or(""));
    }

    if let Some(edits) = value.get("edits").and_then(Value::as_array) {
        let added = edits
            .iter()
            .map(|edit| line_count(text(edit, &NEW_KEYS)))
            .sum();
        let removed = edits
            .iter()
            .map(|edit| line_count(text(edit, &OLD_KEYS)))
            .sum();

        return (Some(added), Some(removed));
    }

    if value.get("content").is_some() {
        return (Some(line_count(text(value, &["content"]))), None);
    }

    let has_new = NEW_KEYS.iter().any(|key| value.get(*key).is_some());

    match has_new {
        true => (
            Some(line_count(text(value, &NEW_KEYS))),
            Some(line_count(text(value, &OLD_KEYS))),
        ),
        false => (None, None),
    }
}

fn patch_counts(patch: &str) -> (Option<u32>, Option<u32>) {
    if !patch.contains("*** ") && !patch.contains("@@") {
        return (None, None);
    }

    let mut added = 0;
    let mut removed = 0;
    let mut in_hunk = false;

    for line in patch.lines() {
        if line.starts_with("*** ") || line.starts_with("@@") {
            in_hunk = true;
        } else if line.starts_with("diff ") {
            in_hunk = false;
        } else if line.starts_with('+') && (in_hunk || !line.starts_with("+++ ")) {
            added += 1;
        } else if line.starts_with('-') && (in_hunk || !line.starts_with("--- ")) {
            removed += 1;
        }
    }

    (Some(added), Some(removed))
}
