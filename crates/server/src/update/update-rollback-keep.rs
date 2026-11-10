use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::access::private_file::write_private_json;
use crate::store::backup::backup_database;
use crate::store::open::DATABASE_FILE;
use crate::store::restore::sync_dir;

pub const KEPT_DIR: &str = "rollback";
pub const KEPT_BINARY: &str = "markhor";
pub const KEPT_RECORD: &str = "rollback.json";
pub const STAGING_DIR: &str = "rollback.new";
pub const RETIRED_DIR: &str = "rollback.old";

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub version: String,
    pub binary: PathBuf,
}

pub fn paths(update_dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    let data_dir = update_dir
        .parent()
        .ok_or("the update folder has no data folder")?;
    let exe =
        std::env::current_exe().map_err(|error| format!("cannot find this binary: {error}"))?;

    Ok((data_dir.to_path_buf(), exe))
}

/* exclusive: never writes through a planted link */
pub fn copy_binary(from: &Path, to: &Path) -> Result<(), String> {
    let failed = |error: io::Error| {
        format!(
            "cannot copy {} to {}: {error}",
            from.display(),
            to.display()
        )
    };
    let mut source = File::open(from).map_err(failed)?;
    let mut target = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o700)
        .open(to)
        .map_err(failed)?;

    io::copy(&mut source, &mut target)
        .and_then(|_| target.set_permissions(source.metadata()?.permissions()))
        .and_then(|()| target.sync_all())
        .map_err(failed)
}

pub fn remove_dir_if_present(path: &Path) -> Result<(), String> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
    }
}

fn present(path: &Path) -> Result<bool, String> {
    path.try_exists()
        .map_err(|error| format!("cannot stat {}: {error}", path.display()))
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

/* the record is written last */
fn complete(kept: &Path) -> Result<bool, String> {
    present(&kept.join(KEPT_RECORD))
}

fn bring_back_older(update_dir: &Path) -> Result<(), String> {
    let kept = update_dir.join(KEPT_DIR);

    discard_staged(update_dir)?;

    if present(&kept)? {
        rename(&kept, &update_dir.join(STAGING_DIR))?;
    }

    rename(&update_dir.join(RETIRED_DIR), &kept)?;
    sync_dir(update_dir)
}

/* a crash between promote's renames */
pub fn recover_rotation(update_dir: &Path) -> Result<(), String> {
    if present(&update_dir.join(RETIRED_DIR))? && !complete(&update_dir.join(KEPT_DIR))? {
        bring_back_older(update_dir)?;
    }

    discard_staged(update_dir)
}

/* the update did not land */
pub fn restore_older(update_dir: &Path) -> Result<(), String> {
    if present(&update_dir.join(RETIRED_DIR))? {
        bring_back_older(update_dir)?;
    }

    discard_staged(update_dir)
}

/* the new version started: one generation stays */
pub fn retire_older(update_dir: &Path) -> Result<(), String> {
    recover_rotation(update_dir)?;
    remove_dir_if_present(&update_dir.join(RETIRED_DIR))
}

pub fn discard_staged(update_dir: &Path) -> Result<(), String> {
    remove_dir_if_present(&update_dir.join(STAGING_DIR))
}

/* VACUUM INTO: consistent while serving */
pub fn stage_previous(data_dir: &Path, update_dir: &Path, kept: &Kept) -> Result<(), String> {
    let staging = update_dir.join(STAGING_DIR);

    restore_older(update_dir)?;

    if let Err(error) = fill(&staging, data_dir, kept) {
        if let Err(cleanup) = remove_dir_if_present(&staging) {
            tracing::warn!(%cleanup, "cannot remove a partial rollback copy");
        }

        return Err(error);
    }

    Ok(())
}

/* the older copy stays until the update lands */
pub fn promote_kept(update_dir: &Path) -> Result<(), String> {
    let kept = update_dir.join(KEPT_DIR);
    let staging = update_dir.join(STAGING_DIR);

    sync_dir(&staging)?;

    match complete(&kept)? {
        true => rename(&kept, &update_dir.join(RETIRED_DIR))?,
        false => remove_dir_if_present(&kept)?,
    }

    rename(&staging, &kept)?;
    sync_dir(update_dir)
}

pub async fn stage_this_version(update_dir: &Path, version: &str) -> Result<(), String> {
    let (data_dir, binary) = paths(update_dir)?;
    let kept = Kept {
        version: version.to_owned(),
        binary,
    };
    let update_dir = update_dir.to_path_buf();

    tokio::task::spawn_blocking(move || stage_previous(&data_dir, &update_dir, &kept))
        .await
        .map_err(|error| format!("the copy task stopped: {error}"))?
}
