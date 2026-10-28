use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::checkpoint::scratch_pin::{claim, is_doomed};
use crate::checkpoint::scratch_sizes::forget;

pub fn aged(dir: &Path, grace: Duration) -> bool {
    fs::metadata(dir)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|made| SystemTime::now().duration_since(made).ok())
        .is_none_or(|age| age >= grace)
}

/* removes an unpinned snapshot; false while a reader holds it */
pub fn discard(dir: &Path) -> bool {
    let Some(doomed) = claim(dir) else {
        return false;
    };

    forget(dir);
    remove(&doomed);

    true
}

pub fn entries(chat_dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(chat_dir)
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default()
}

/* snapshots readers may use */
pub fn generations(chat_dir: &Path) -> Vec<PathBuf> {
    let mut all = entries(chat_dir);

    all.retain(|dir| !is_doomed(dir));

    all
}

pub fn remove(dir: &Path) {
    forget(dir);

    if let Err(error) = fs::remove_dir_all(dir)
        && error.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(path = %dir.display(), %error, "scratch snapshot not removed");
    }
}
