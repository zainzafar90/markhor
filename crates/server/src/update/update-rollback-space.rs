use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use crate::maintenance::disk::free_bytes;
use crate::maintenance::status::store_bytes;
use crate::update::rollback_keep::paths;

const MB: u64 = 1024 * 1024;
const HEADROOM: u64 = 256 * MB;

/* archive, unpacked package, kept binary */
pub fn space_needed(binary: u64, database: u64) -> u64 {
    binary
        .saturating_mul(3)
        .saturating_add(database)
        .saturating_add(HEADROOM)
}

pub fn check_space(free: u64, needed: u64) -> Result<(), String> {
    if free >= needed {
        return Ok(());
    }

    Err(format!(
        "Not enough free disk to update: {} MB free, {} MB needed; nothing was installed",
        free / MB,
        needed.div_ceil(MB)
    ))
}

fn size_of(path: &Path) -> Result<u64, String> {
    match fs::metadata(path) {
        Ok(meta) => Ok(meta.len()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(format!("cannot stat {}: {error}", path.display())),
    }
}

fn device(path: &Path) -> Result<u64, String> {
    fs::metadata(path)
        .map(|meta| meta.dev())
        .map_err(|error| format!("cannot stat {}: {error}", path.display()))
}

/* the installer writes markhor.new beside markhor */
fn measure(update_dir: &Path) -> Result<Vec<(u64, u64)>, String> {
    let (data_dir, exe) = paths(update_dir)?;
    let binary = size_of(&exe)?;
    let package = space_needed(binary, store_bytes(&data_dir)?);
    let binary_dir = exe.parent().ok_or("this binary has no folder")?;

    if device(update_dir)? == device(binary_dir)? {
        return Ok(vec![(
            free_bytes(update_dir)?,
            package.saturating_add(binary),
        )]);
    }

    Ok(vec![
        (free_bytes(update_dir)?, package),
        (free_bytes(binary_dir)?, binary.saturating_add(HEADROOM)),
    ])
}

pub fn preflight(update_dir: &Path) -> Result<(), String> {
    let checks = measure(update_dir)
        .map_err(|error| format!("Could not check free disk ({error}); nothing was installed"))?;

    checks
        .into_iter()
        .try_for_each(|(free, needed)| check_space(free, needed))
}
