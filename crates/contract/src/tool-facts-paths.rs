use serde_json::Value;

use crate::tool_facts::{PATH_KEYS, text_of};

pub fn edit_paths(input: &str, value: Option<&Value>) -> Vec<String> {
    let Some(value) = value else {
        return patch_paths(input);
    };

    if let Some(path) = text_of(value, &PATH_KEYS) {
        return vec![path];
    }

    if let Some(changes) = value.get("changes").and_then(Value::as_array) {
        let found: Vec<String> = changes
            .iter()
            .filter_map(|change| change.get("path")?.as_str().map(str::to_owned))
            .collect();

        if !found.is_empty() {
            return found;
        }
    }

    text_of(value, &["input", "patch"]).map_or_else(Vec::new, |patch| patch_paths(&patch))
}

/* every file header of an apply_patch body */
fn patch_paths(patch: &str) -> Vec<String> {
    patch
        .lines()
        .filter_map(|line| {
            ["*** Add File: ", "*** Update File: ", "*** Delete File: "]
                .iter()
                .find_map(|head| line.strip_prefix(head))
                .map(|path| path.trim().to_owned())
        })
        .collect()
}

#[cfg(test)]
#[path = "tool-facts-paths-tests.rs"]
mod tests;
