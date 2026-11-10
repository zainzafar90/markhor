use crate::chat::chat_suggest_slash::subsequence;
use crate::ffi::ffi_records_suggest::Suggestion;

pub const LIMIT: usize = 20;

/* folders end with a slash */
pub struct Entry {
    path: String,
    lower: String,
    name_at: usize,
    folder: bool,
}

fn entry(path: &str, folder: bool) -> Entry {
    let trimmed = if folder {
        &path[..path.len() - 1]
    } else {
        path
    };

    Entry {
        path: path.to_owned(),
        lower: path.to_lowercase(),
        name_at: trimmed.rfind('/').map_or(0, |at| at + 1),
        folder,
    }
}

/* built once per listing, not per keystroke */
pub fn index(files: &[String]) -> Vec<Entry> {
    let mut folders = std::collections::BTreeSet::new();

    for file in files {
        for (at, _) in file.match_indices('/') {
            folders.insert(file[..=at].to_owned());
        }
    }

    folders
        .iter()
        .map(|path| entry(path, true))
        .chain(files.iter().map(|path| entry(path, false)))
        .collect()
}

fn token_score(item: &Entry, token: &str) -> u32 {
    if item.lower.starts_with(token) {
        return 5;
    }

    let name = item.lower.get(item.name_at..).unwrap_or("");

    if name.starts_with(token) {
        return 4;
    }

    let Some(found) = item.lower.find(token) else {
        return u32::from(subsequence(&item.lower, token));
    };

    let before = item.lower[..found].chars().last();

    if before.is_none_or(|c| "/-_. ".contains(c)) {
        3
    } else {
        2
    }
}

fn score(item: &Entry, tokens: &[String]) -> u32 {
    let mut total = 0;

    for token in tokens {
        match token_score(item, token) {
            0 => return 0,
            each => total += each,
        }
    }

    total
}

fn suggestion(item: &Entry) -> Suggestion {
    let path = if item.path.chars().any(char::is_whitespace) {
        format!("\"{}\"", item.path)
    } else {
        item.path.clone()
    };

    Suggestion {
        label: item.path.clone(),
        detail: None,
        insert: if item.folder {
            format!("@{path}")
        } else {
            format!("@{path} ")
        },
        folder: item.folder,
    }
}

/* shallower paths win ties */
pub fn rank(index: &[Entry], query: &str) -> (Vec<Suggestion>, bool) {
    let tokens: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let mut found: Vec<(u32, &Entry)> = index
        .iter()
        .map(|item| {
            let each = if tokens.is_empty() {
                u32::from(item.name_at == 0)
            } else {
                score(item, &tokens)
            };

            (each, item)
        })
        .filter(|(each, _)| *each > 0)
        .collect();
    let more = found.len() > LIMIT;

    found.sort_by_key(|(each, item)| (std::cmp::Reverse(*each), item.name_at));

    (
        found
            .into_iter()
            .take(LIMIT)
            .map(|(_, item)| suggestion(item))
            .collect(),
        more,
    )
}

#[cfg(test)]
#[path = "chat-suggest-mention-tests.rs"]
mod tests;
