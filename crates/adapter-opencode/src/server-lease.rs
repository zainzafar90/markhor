use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

use tokio::sync::Notify;

use crate::server::ServerProcess;

/* what decides a shared server's life */
#[derive(Debug)]
pub struct Usage {
    turns: AtomicUsize,
    hung: AtomicBool,
    /* a probe answering right after the first read */
    #[cfg(test)]
    pub(crate) clear_after_read: AtomicBool,
    life: Mutex<Life>,
    /* the last turn let go */
    pub ended: Notify,
    /* OpenCode scopes activity by directory */
    directories: Mutex<BTreeSet<String>>,
}

#[derive(Debug)]
struct Life {
    idle_since: Instant,
    /* bumped whenever a turn takes or drops */
    epoch: u64,
    /* a check since then found no native work */
    quiet: bool,
}

/* held while a turn needs the server */
#[derive(Debug)]
pub struct Lease(Arc<Usage>);

/* an upgrade swaps the path or the file */
pub type BinaryStamp = (PathBuf, SystemTime);

pub fn binary_stamp(binary: &Path) -> Option<BinaryStamp> {
    let path = binary.canonicalize().ok()?;
    let modified = path.metadata().and_then(|meta| meta.modified()).ok()?;

    Some((path, modified))
}

impl Default for Usage {
    fn default() -> Self {
        Self {
            turns: AtomicUsize::new(0),
            hung: AtomicBool::new(false),
            #[cfg(test)]
            clear_after_read: AtomicBool::new(false),
            life: Mutex::new(Life {
                idle_since: Instant::now(),
                epoch: 0,
                quiet: false,
            }),
            ended: Notify::new(),
            directories: Mutex::new(BTreeSet::new()),
        }
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

impl Usage {
    pub fn lease(self: &Arc<Self>) -> Lease {
        self.turns.fetch_add(1, Ordering::SeqCst);
        self.unsettle();

        Lease(self.clone())
    }

    pub fn in_use(&self) -> bool {
        self.turns.load(Ordering::SeqCst) > 0
    }

    pub fn hung(&self) -> bool {
        let hung = self.hung.load(Ordering::SeqCst);

        #[cfg(test)]
        if hung && self.clear_after_read.swap(false, Ordering::SeqCst) {
            self.hung.store(false, Ordering::SeqCst);
        }

        hung
    }

    /* a turn saw the server stop answering */
    pub fn mark_hung(&self) {
        self.hung.store(true, Ordering::SeqCst);
    }

    /* the server answered after all */
    pub fn clear_hung(&self) {
        self.hung.store(false, Ordering::SeqCst);
    }

    pub fn serves(&self, directory: &str) {
        locked(&self.directories).insert(directory.to_owned());
    }

    pub fn directories(&self) -> Vec<String> {
        locked(&self.directories).iter().cloned().collect()
    }

    pub fn idle_for(&self) -> Option<Duration> {
        if self.in_use() {
            return None;
        }

        Some(locked(&self.life).idle_since.elapsed())
    }

    /* found native work: wait a full idle period */
    pub fn touch(&self) {
        locked(&self.life).idle_since = Instant::now();
    }

    /* no turn and no known native work */
    pub fn quiet(&self) -> bool {
        !self.in_use() && locked(&self.life).quiet
    }

    pub fn epoch(&self) -> u64 {
        locked(&self.life).epoch
    }

    /* ignored when a turn came or went since */
    pub fn learned(&self, epoch: u64, quiet: bool) {
        let mut life = locked(&self.life);

        if life.epoch == epoch {
            life.quiet = quiet;
        }
    }

    fn unsettle(&self) {
        let mut life = locked(&self.life);

        life.epoch += 1;
        life.quiet = false;
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        self.0.unsettle();

        if self.0.turns.fetch_sub(1, Ordering::SeqCst) != 1 {
            return;
        }

        locked(&self.0.life).idle_since = Instant::now();
        self.0.ended.notify_one();
    }
}

pub type Current = Mutex<Option<ServerProcess>>;
