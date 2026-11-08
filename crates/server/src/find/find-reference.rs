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

/* false inside code spans and after a backslash */
fn live_marks(line: &str) -> Vec<bool> {
    let bytes = line.as_bytes();
    let mut live = vec![true; bytes.len()];
    let mut at = 0;

    while at < bytes.len() {
        match bytes[at] {
            b'\\' if at + 1 < bytes.len() => {
                live[at + 1] = false;
                at += 2;
            }
            b'`' => {
                let open = run_len(bytes, at);
                let close = closing_run(bytes, at + open, open);

                if let Some(end) = close {
                    live[at..end].fill(false);
                    at = end;
                } else {
                    at += open;
                }
            }
            _ => at += 1,
        }
    }

    live
}

fn run_len(bytes: &[u8], from: usize) -> usize {
    bytes[from..].iter().take_while(|&&b| b == b'`').count()
}

/* end of next backtick run of len */
fn closing_run(bytes: &[u8], mut from: usize, len: usize) -> Option<usize> {
    while from < bytes.len() {
        if bytes[from] != b'`' {
            from += 1;
            continue;
        }

        let run = run_len(bytes, from);

        if run == len {
            return Some(from + run);
        }

        from += run;
    }

    None
}

/* [label][id] shows the label; undefined ids stay */
pub fn strip_references<'a>(line: &'a str, ids: &HashSet<String>) -> Cow<'a, str> {
    if ids.is_empty() {
        return Cow::Borrowed(line);
    }

    let live = live_marks(line);
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut kept = 0;
    let mut at = 0;

    while let Some(offset) = line[at..].find("][") {
        let found = at + offset;

        if !(live[found] && live[found + 1]) {
            at = found + 1;
            continue;
        }

        let start = found + 2;
        let end = (start..bytes.len()).find(|&i| live[i] && matches!(bytes[i], b'[' | b']'));

        at = start;

        if let Some(end) = end
            && bytes[end] == b']'
            && ids.contains(&normalize(&line[start..end]))
        {
            out.push_str(&line[kept..found + 1]);
            kept = end + 1;
            at = kept;
        }
    }

    out.push_str(&line[kept..]);

    Cow::Owned(out)
}
