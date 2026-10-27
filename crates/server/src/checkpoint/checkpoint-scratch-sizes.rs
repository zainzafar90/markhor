use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use crate::checkpoint::store::tree_size;
use crate::sync::poison_lock::lock;

/* kept snapshots never grow; measured once, until removed */
static KEPT: LazyLock<Mutex<HashMap<PathBuf, Option<u64>>>> = LazyLock::new(Mutex::default);

pub fn mark_kept(dir: &Path) {
    lock(&KEPT).insert(dir.to_owned(), None);
}

pub fn forget(dir: &Path) {
    lock(&KEPT).remove(dir);
}

pub fn size_of(dir: &Path) -> u64 {
    let known = lock(&KEPT).get(dir).copied();

    match known {
        Some(Some(size)) => size,
        Some(None) => {
            let size = tree_size(dir);

            if let Some(slot) = lock(&KEPT).get_mut(dir) {
                *slot = Some(size);
            }

            size
        }
        None => tree_size(dir),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_kept_snapshot_is_measured_once_and_a_loose_one_every_time() {
        let root = tempfile::tempdir().unwrap();
        let (kept, loose) = (root.path().join("kept"), root.path().join("loose"));

        for dir in [&kept, &loose] {
            fs::create_dir(dir).unwrap();
            fs::write(dir.join("blob"), [1u8; 10]).unwrap();
        }

        mark_kept(&kept);
        assert_eq!((size_of(&kept), size_of(&loose)), (10, 10));

        for dir in [&kept, &loose] {
            fs::write(dir.join("blob"), [1u8; 30]).unwrap();
        }

        assert_eq!((size_of(&kept), size_of(&loose)), (10, 30));

        forget(&kept);
        assert_eq!(size_of(&kept), 30);
    }
}
