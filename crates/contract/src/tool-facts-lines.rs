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

fn hunk_lengths(header: &str) -> Option<(u32, u32)> {
    let mut parts = header.split_whitespace().skip(1);
    let old = parts.next()?.strip_prefix('-')?;
    let new = parts.next()?.strip_prefix('+')?;

    Some((range_len(old)?, range_len(new)?))
}

fn range_len(range: &str) -> Option<u32> {
    match range.split_once(',') {
        Some((_, len)) => len.parse().ok(),
        None => Some(1),
    }
}

/* Open: Codex hunk, no lengths */
enum Hunk {
    Closed,
    Open,
    Bounded { old: u32, new: u32 },
}

fn patch_counts(patch: &str) -> (Option<u32>, Option<u32>) {
    if !patch.contains("*** ") && !patch.contains("@@") {
        return (None, None);
    }

    let mut added = 0;
    let mut removed = 0;
    let mut hunk = Hunk::Closed;

    for line in patch.lines() {
        hunk = match hunk {
            Hunk::Bounded { old, new } if old > 0 || new > 0 => match line.chars().next() {
                Some('+') => {
                    added += 1;
                    Hunk::Bounded {
                        old,
                        new: new.saturating_sub(1),
                    }
                }
                Some('-') => {
                    removed += 1;
                    Hunk::Bounded {
                        old: old.saturating_sub(1),
                        new,
                    }
                }
                Some('\\') => Hunk::Bounded { old, new },
                _ => Hunk::Bounded {
                    old: old.saturating_sub(1),
                    new: new.saturating_sub(1),
                },
            },
            _ => match line {
                _ if line.starts_with("@@") => match hunk_lengths(line) {
                    Some((old, new)) => Hunk::Bounded { old, new },
                    None => Hunk::Open,
                },
                _ if line.starts_with("*** ") => Hunk::Open,
                _ if line.starts_with("diff ") => Hunk::Closed,
                _ if matches!(hunk, Hunk::Open) && line.starts_with('+') => {
                    added += 1;
                    Hunk::Open
                }
                _ if matches!(hunk, Hunk::Open) && line.starts_with('-') => {
                    removed += 1;
                    Hunk::Open
                }
                _ => match hunk {
                    Hunk::Open => Hunk::Open,
                    _ => Hunk::Closed,
                },
            },
        };
    }

    (Some(added), Some(removed))
}
