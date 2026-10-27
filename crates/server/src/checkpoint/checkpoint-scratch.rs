use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use zenro_contract::ids::ConversationId;

use crate::checkpoint::store::ProjectStore;

/* a read in flight ends well inside this */
pub const GRACE: Duration = Duration::from_secs(60);
const NEWEST_KEPT: usize = 2;
const MAX_KEPT: usize = 8;

/* one "so far" read's objects and index; removed unless kept */
pub struct Scratch {
    dir: PathBuf,
    kept: bool,
}

impl Scratch {
    /* its objects read the durable store, so old trees resolve */
    pub fn create(store: &ProjectStore, chat: ConversationId) -> io::Result<Self> {
        let chat_dir = store.live_dir(chat);

        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        /* names sort oldest first */
        let dir = chat_dir.join(format!("{nanos:040}-{}", uuid::Uuid::now_v7().simple()));
        let scratch = Self { dir, kept: false };

        fs::create_dir_all(scratch.objects().join("info"))?;
        fs::write(
            scratch.objects().join("info/alternates"),
            format!("{}\n", store.dir().join("objects").display()),
        )?;
        trim(&chat_dir, NEWEST_KEPT, GRACE);

        Ok(scratch)
    }

    pub fn objects(&self) -> PathBuf {
        self.dir.join("objects")
    }

    pub fn index(&self) -> PathBuf {
        self.dir.join("index")
    }

    /* the tree stays readable for its file patches */
    pub fn keep(mut self) -> PathBuf {
        self.kept = true;

        self.objects()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if !self.kept {
            remove(&self.dir);
        }
    }
}

/* newest first */
pub fn kept_objects(store: &ProjectStore, chat: ConversationId) -> Vec<PathBuf> {
    let mut names = generations(&store.live_dir(chat));

    names.sort_by(|a, b| b.cmp(a));

    names.into_iter().map(|dir| dir.join("objects")).collect()
}

/* every chat's snapshots past the grace; the store is write-locked */
pub fn trim_all(store: &ProjectStore) {
    let Ok(chats) = fs::read_dir(store.live_root()) else {
        return;
    };

    for chat in chats.flatten() {
        trim(&chat.path(), 0, GRACE);

        /* fails while a snapshot remains */
        let _ = fs::remove_dir(chat.path());
    }
}

/* the newest few stay; others go once old, or past the cap */
fn trim(chat_dir: &Path, newest: usize, grace: Duration) {
    let mut found = generations(chat_dir);

    found.sort_by(|a, b| b.cmp(a));

    for (rank, dir) in found.iter().enumerate() {
        let old = fs::metadata(dir)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|made| SystemTime::now().duration_since(made).ok())
            .is_none_or(|age| age >= grace);

        if rank >= MAX_KEPT || (rank >= newest && old) {
            remove(dir);
        }
    }
}

fn generations(chat_dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(chat_dir)
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default()
}

fn remove(dir: &Path) {
    if let Err(error) = fs::remove_dir_all(dir)
        && error.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(path = %dir.display(), %error, "scratch snapshot not removed");
    }
}

#[cfg(test)]
#[path = "checkpoint-scratch-tests.rs"]
mod tests;
