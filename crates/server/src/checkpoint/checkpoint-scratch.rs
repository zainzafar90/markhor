use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime};

use zenro_contract::ids::ConversationId;

pub use crate::checkpoint::scratch_pin::Pin;
use crate::checkpoint::scratch_pin::pinned;
use crate::checkpoint::store::{ProjectStore, tree_size};
use crate::sync::poison_lock::lock;

/* a read in flight ends well inside this */
pub const GRACE: Duration = Duration::from_secs(60);
const NEWEST_KEPT: usize = 2;
const MAX_KEPT: usize = 8;

/* all chats of a project together */
pub const LIVE_BUDGET: u64 = 256 * 1024 * 1024;

/* stores with an expiry timer running */
static WATCHED: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);

/* one "so far" read's objects and index; removed unless kept */
pub struct Scratch {
    dir: PathBuf,
    kept: bool,
    _pin: Pin,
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
        let scratch = Self {
            _pin: Pin::of(&dir),
            dir,
            kept: false,
        };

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

    /* room for it in the project's budget, evicting old unpinned ones */
    pub fn admit(&self, store: &ProjectStore, budget: u64) -> bool {
        let mut all: Vec<PathBuf> = fs::read_dir(store.live_root())
            .map(|chats| {
                chats
                    .flatten()
                    .flat_map(|chat| generations(&chat.path()))
                    .collect()
            })
            .unwrap_or_default();

        all.sort_by_key(|dir| dir.file_name().map(ToOwned::to_owned));

        let mut total: u64 = all.iter().map(|dir| tree_size(dir)).sum();

        for dir in all.iter().filter(|dir| !pinned(dir)) {
            if total <= budget {
                break;
            }

            total = total.saturating_sub(tree_size(dir));
            remove(dir);
        }

        total <= budget
    }

    /* the tree stays readable for its file patches */
    pub fn keep(mut self) {
        self.kept = true;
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

/* every chat's unpinned snapshots past the grace */
pub fn trim_all(store: &ProjectStore, grace: Duration) {
    let Ok(chats) = fs::read_dir(store.live_root()) else {
        return;
    };

    for chat in chats.flatten() {
        trim(&chat.path(), 0, grace);

        /* fails while a snapshot remains */
        let _ = fs::remove_dir(chat.path());
    }
}

/* snapshots go once old; a timer ends the lifetime when reads stop */
pub fn expire_later(store: &ProjectStore) {
    watch(store, GRACE, GRACE);
}

fn watch(store: &ProjectStore, every: Duration, grace: Duration) {
    if !lock(&WATCHED).insert(store.dir().to_owned()) {
        return;
    }

    let store = store.clone();

    tokio::spawn(async move {
        loop {
            tokio::time::sleep(every).await;

            let swept = store.clone();
            let _ = tokio::task::spawn_blocking(move || trim_all(&swept, grace)).await;
            let mut watched = lock(&WATCHED);

            if fs::read_dir(store.live_root()).is_ok_and(|mut left| left.next().is_some()) {
                continue;
            }

            watched.remove(store.dir());

            return;
        }
    });
}

/* the newest few stay; others go once old, or past the cap; pinned never */
fn trim(chat_dir: &Path, newest: usize, grace: Duration) {
    let mut found = generations(chat_dir);

    found.sort_by(|a, b| b.cmp(a));

    for (rank, dir) in found.iter().enumerate() {
        let old = fs::metadata(dir)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|made| SystemTime::now().duration_since(made).ok())
            .is_none_or(|age| age >= grace);

        if (rank >= MAX_KEPT || (rank >= newest && old)) && !pinned(dir) {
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
