use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

type Locks = HashMap<(String, &'static str), Arc<Mutex<()>>>;

static LOCKS: Mutex<Option<Locks>> = Mutex::new(None);

/* every client over one cache folder shares one lock per kind */
pub fn shared_lock(dir: &str, kind: &'static str) -> Arc<Mutex<()>> {
    if dir.is_empty() {
        return Arc::default();
    }

    let mut held = LOCKS.lock().unwrap_or_else(PoisonError::into_inner);

    held.get_or_insert_with(HashMap::new)
        .entry((dir.to_owned(), kind))
        .or_default()
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_folder_shares_a_lock_and_no_folder_shares_none() {
        let first = shared_lock("/a", "pairing");

        assert!(Arc::ptr_eq(&first, &shared_lock("/a", "pairing")));
        assert!(!Arc::ptr_eq(&first, &shared_lock("/b", "pairing")));
        assert!(!Arc::ptr_eq(&first, &shared_lock("/a", "vault")));
        assert!(!Arc::ptr_eq(
            &shared_lock("", "pairing"),
            &shared_lock("", "pairing")
        ));
    }
}
