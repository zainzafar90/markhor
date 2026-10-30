use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use markhor_contract::ids::ConversationId;

use crate::checkpoint::scratch_dirs::{aged, discard, entries, generations, remove};
pub use crate::checkpoint::scratch_expiry::keep_if_within_budget;
pub use crate::checkpoint::scratch_pin::Pin;
use crate::checkpoint::scratch_pin::{is_doomed, pinned};
use crate::checkpoint::scratch_sizes::{mark_kept, size_of};
use crate::checkpoint::store::ProjectStore;

/* a read in flight ends well inside this */
pub const GRACE: Duration = Duration::from_secs(60);
const NEWEST_KEPT: usize = 2;
const MAX_KEPT: usize = 8;

/* all chats of a project together */
pub const LIVE_BUDGET: u64 = 256 * 1024 * 1024;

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

        let mut total: u64 = all.iter().map(|dir| size_of(dir)).sum();

        for dir in all.iter().filter(|dir| !pinned(dir)) {
            if total <= budget {
                break;
            }

            let size = size_of(dir);

            if discard(dir) {
                total = total.saturating_sub(size);
            }
        }

        total <= budget
    }

    /* the tree stays readable for its file patches */
    pub fn keep(mut self) {
        mark_kept(&self.dir);
        self.kept = true;
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if self.kept {
            return;
        }

        let dir = std::mem::take(&mut self.dir);

        /* never walk a tree on an async worker */
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => {
                runtime.spawn_blocking(move || remove(&dir));
            }
            Err(_) => remove(&dir),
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

/* the newest few stay; others go once old, or past the cap; pinned never */
fn trim(chat_dir: &Path, newest: usize, grace: Duration) {
    let (doomed, mut found): (Vec<PathBuf>, Vec<PathBuf>) = entries(chat_dir)
        .into_iter()
        .partition(|dir| is_doomed(dir));

    found.sort_by(|a, b| b.cmp(a));

    /* a removal that a crash cut short */
    for dir in doomed.iter().filter(|dir| aged(dir, grace)) {
        remove(dir);
    }

    for (rank, dir) in found.iter().enumerate() {
        if rank >= MAX_KEPT || (rank >= newest && aged(dir, grace)) {
            discard(dir);
        }
    }
}

#[cfg(test)]
#[path = "checkpoint-scratch-tests.rs"]
mod tests;
