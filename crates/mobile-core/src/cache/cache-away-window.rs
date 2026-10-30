use markhor_contract::block::ConversationSummary;
use serde::{Deserialize, Serialize};

use crate::cache::cache_file::{read_json, remove, write_json};
use crate::ffi::ffi_error::CoreError;

pub const FILE: &str = "inbox-cache.window.json";

#[derive(Serialize, Deserialize)]
struct Saved {
    pairing_id: String,
    since: i64,
    until: i64,
    before: Vec<ConversationSummary>,
}

pub type Window = (i64, i64, Vec<ConversationSummary>);

/* the away window stays on disk until the user dismisses it */
pub fn save(
    dir: &str,
    pairing_id: &str,
    (since, until, before): (i64, i64, &[ConversationSummary]),
) -> Result<(), CoreError> {
    let saved = Saved {
        pairing_id: pairing_id.to_owned(),
        since,
        until,
        before: before.to_vec(),
    };

    write_json(dir, FILE, &saved)
}

pub fn load(dir: &str, pairing_id: &str) -> Result<Option<Window>, CoreError> {
    Ok(read_json::<Saved>(dir, FILE)?
        .filter(|saved| saved.pairing_id == pairing_id)
        .map(|saved| (saved.since, saved.until, saved.before)))
}

pub fn clear(dir: &str) -> Result<(), CoreError> {
    remove(dir, FILE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inbox::inbox_kit::waiting;

    #[test]
    fn a_window_is_kept_for_its_pairing_until_cleared() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_str().unwrap();
        let before = [waiting(4)];

        save(path, "a", (10, 20, &before)).unwrap();
        assert_eq!(load(path, "b").unwrap(), None);
        assert_eq!(load(path, "a").unwrap(), Some((10, 20, before.to_vec())));
        assert_eq!(load(path, "a").unwrap().map(|each| each.1), Some(20));
        clear(path).unwrap();
        assert_eq!(load(path, "a").unwrap(), None);
    }
}
