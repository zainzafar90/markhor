use std::fs::{self, DirBuilder, File};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::access::private_file::write_private_json;
use crate::maintenance::disk::free_bytes;
use crate::store::backup::backup_database;
use crate::store::open::DATABASE_FILE;

pub const KEPT_DIR: &str = "rollback";
pub const KEPT_BINARY: &str = "markhor";
pub const KEPT_RECORD: &str = "rollback.json";
const STAGING_DIR: &str = "rollback.new";
const RETIRED_DIR: &str = "rollback.old";
const MB: u64 = 1024 * 1024;
const HEADROOM: u64 = 256 * MB;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub version: String,
    pub binary: PathBuf,
}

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

fn paths(update_dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    let data_dir = update_dir
        .parent()
        .ok_or("the update folder has no data folder")?;
    let exe =
        std::env::current_exe().map_err(|error| format!("cannot find this binary: {error}"))?;

    Ok((data_dir.to_path_buf(), exe))
}

fn measure(update_dir: &Path) -> Result<(u64, u64), String> {
    let (data_dir, exe) = paths(update_dir)?;
    let database = size_of(&data_dir.join(DATABASE_FILE))?;

    Ok((
        free_bytes(&data_dir)?,
        space_needed(size_of(&exe)?, database),
    ))
}

pub fn preflight(update_dir: &Path) -> Result<(), String> {
    let (free, needed) = measure(update_dir)
        .map_err(|error| format!("Could not check free disk ({error}); nothing was installed"))?;

    check_space(free, needed)
}

pub fn copy_binary(from: &Path, to: &Path) -> Result<(), String> {
    fs::copy(from, to)
        .and_then(|_| File::open(to)?.sync_all())
        .map_err(|error| {
            format!(
                "cannot copy {} to {}: {error}",
                from.display(),
                to.display()
            )
        })
}

pub fn remove_dir_if_present(path: &Path) -> Result<(), String> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
    }
}

fn rename(from: &Path, to: &Path) -> Result<(), String> {
    fs::rename(from, to).map_err(|error| {
        format!(
            "cannot move {} to {}: {error}",
            from.display(),
            to.display()
        )
    })
}

fn fill(staging: &Path, data_dir: &Path, kept: &Kept) -> Result<(), String> {
    DirBuilder::new()
        .mode(0o700)
        .create(staging)
        .map_err(|error| format!("cannot create {}: {error}", staging.display()))?;
    copy_binary(&kept.binary, &staging.join(KEPT_BINARY))?;
    backup_database(data_dir, &staging.join(DATABASE_FILE))?;
    write_private_json(&staging.join(KEPT_RECORD), kept)
}

/* only the kept copy is ever replaced */
fn promote(update_dir: &Path, staging: &Path) -> Result<(), String> {
    let kept = update_dir.join(KEPT_DIR);
    let retired = update_dir.join(RETIRED_DIR);

    remove_dir_if_present(&retired)?;

    if kept.exists() {
        rename(&kept, &retired)?;
    }

    rename(staging, &kept)?;
    remove_dir_if_present(&retired)
}

/* VACUUM INTO: consistent while serving */
pub fn keep_previous(data_dir: &Path, update_dir: &Path, kept: &Kept) -> Result<(), String> {
    let staging = update_dir.join(STAGING_DIR);

    remove_dir_if_present(&staging)?;

    if let Err(error) = fill(&staging, data_dir, kept) {
        if let Err(cleanup) = remove_dir_if_present(&staging) {
            tracing::warn!(%cleanup, "cannot remove a partial rollback copy");
        }

        return Err(error);
    }

    promote(update_dir, &staging)
}

pub async fn keep_this_version(update_dir: &Path, version: &str) -> Result<(), String> {
    let (data_dir, binary) = paths(update_dir)?;
    let kept = Kept {
        version: version.to_owned(),
        binary,
    };
    let update_dir = update_dir.to_path_buf();

    tokio::task::spawn_blocking(move || keep_previous(&data_dir, &update_dir, &kept))
        .await
        .map_err(|error| format!("the copy task stopped: {error}"))?
}
