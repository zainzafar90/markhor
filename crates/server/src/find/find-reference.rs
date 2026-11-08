use std::borrow::Cow;
use std::collections::HashSet;

use crate::find::visible::{Fence, closes, definition_id, opens};

fn normalize(id: &str) -> String {
    id.trim().to_lowercase()
}

/* ids defined outside code fences */
pub fn reference_ids(source: &str) -> HashSet<String> {
    let mut ids = HashSet::new();
    let mut open: Option<Fence> = None;

    for line in source.split_inclusive('\n') {
        match open {
            Some(fence) if closes(line, fence) => open = None,
            Some(_) => {}
            None => match opens(line) {
                Some((fence, _)) => open = Some(fence),
                None => ids.extend(definition_id(line).map(normalize)),
            },
        }
    }

    ids
}

/* [label][id] shows the label only; undefined ids are text */
pub fn strip_references<'a>(line: &'a str, ids: &HashSet<String>) -> Cow<'a, str> {
    if ids.is_empty() {
        return Cow::Borrowed(line);
    }

    let mut out = String::with_capacity(line.len());
    let mut rest = line;

    while let Some(found) = rest.find("][") {
        let tail = &rest[found + 2..];
        let id_len = tail
            .find(['[', ']'])
            .filter(|&at| tail.as_bytes()[at] == b']');

        match id_len {
            Some(len) if ids.contains(&normalize(&tail[..len])) => {
                out.push_str(&rest[..found + 1]);
                rest = &tail[len + 1..];
            }
            _ => {
                out.push_str(&rest[..found + 2]);
                rest = tail;
            }
        }
    }

    out.push_str(rest);

    Cow::Owned(out)
}
