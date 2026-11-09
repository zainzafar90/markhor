use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use crate::access::device_meta::meta_path;
use crate::access::device_record::Device;

const MAX_DIRS: usize = 64;

type Stamp = Option<(u64, u64, i64, i64, u32)>;

struct Entry {
    stamp: [Stamp; 2],
    devices: Arc<Vec<Device>>,
    #[cfg(test)]
    loads: usize,
}

static CACHE: LazyLock<Mutex<HashMap<PathBuf, Entry>>> = LazyLock::new(Mutex::default);

/* rename and chmod both change it */
fn stamp(path: &Path) -> Result<Stamp, String> {
    match fs::metadata(path) {
        Ok(m) => Ok(Some((
            m.ino(),
            m.len(),
            m.ctime(),
            m.ctime_nsec(),
            m.mode(),
        ))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("cannot stat {}: {error}", path.display())),
    }
}

fn stamps(data_dir: &Path, devices_file: &Path) -> Result<[Stamp; 2], String> {
    Ok([stamp(devices_file)?, stamp(&meta_path(data_dir))?])
}

/* reloads when either credential file changed on disk */
pub(in crate::access) fn cached_devices(
    data_dir: &Path,
    devices_file: &Path,
    load: impl FnOnce() -> Result<Vec<Device>, String>,
) -> Result<Arc<Vec<Device>>, String> {
    let now = stamps(data_dir, devices_file)?;
    let mut cache = CACHE
        .lock()
        .map_err(|_| "device cache poisoned".to_owned())?;

    if let Some(entry) = cache.get(data_dir)
        && entry.stamp == now
    {
        return Ok(Arc::clone(&entry.devices));
    }

    let devices = Arc::new(load()?);

    if cache.len() >= MAX_DIRS && !cache.contains_key(data_dir) {
        cache.clear();
    }

    #[cfg(test)]
    let loads = cache.get(data_dir).map_or(0, |entry| entry.loads) + 1;

    cache.insert(
        data_dir.to_path_buf(),
        Entry {
            stamp: now,
            devices: Arc::clone(&devices),
            #[cfg(test)]
            loads,
        },
    );

    Ok(devices)
}

/* called after every in-process write */
pub(in crate::access) fn forget_devices(data_dir: &Path) {
    if let Ok(mut cache) = CACHE.lock() {
        cache.remove(data_dir);
    }
}

#[cfg(test)]
pub(in crate::access) fn cache_loads(data_dir: &Path) -> usize {
    CACHE
        .lock()
        .map(|cache| cache.get(data_dir).map_or(0, |entry| entry.loads))
        .unwrap_or(0)
}

#[cfg(test)]
#[path = "device-cache-tests.rs"]
mod tests;
