use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use crate::sync::poison_lock::lock;

/* snapshots a diff or patch is reading; trimming leaves them */
static PINS: LazyLock<Mutex<HashMap<PathBuf, usize>>> = LazyLock::new(Mutex::default);

pub struct Pin(PathBuf);

impl Pin {
    pub fn of(generation: &Path) -> Self {
        *lock(&PINS).entry(generation.to_owned()).or_default() += 1;

        Self(generation.to_owned())
    }
}

impl Drop for Pin {
    fn drop(&mut self) {
        let mut pins = lock(&PINS);

        if let Some(count) = pins.get_mut(&self.0) {
            *count -= 1;

            if *count == 0 {
                pins.remove(&self.0);
            }
        }
    }
}

const DOOMED: &str = "gone";

pub fn pinned(generation: &Path) -> bool {
    lock(&PINS).contains_key(generation)
}

/* a snapshot being removed; readers never list it */
pub fn is_doomed(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == DOOMED)
}

/* the pin check and the rename share the lock, so no pin lands between */
pub fn claim(generation: &Path) -> Option<PathBuf> {
    let pins = lock(&PINS);

    if pins.contains_key(generation) {
        return None;
    }

    let doomed = generation.with_extension(DOOMED);

    match std::fs::rename(generation, &doomed) {
        Ok(()) => Some(doomed),
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!(path = %generation.display(), %error, "scratch snapshot not claimed");
            }

            None
        }
    }
}
