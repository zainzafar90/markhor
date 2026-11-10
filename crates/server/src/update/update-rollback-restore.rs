use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::access::private_file::read_private_json;
use crate::store::lock::lock_data_dir;
use crate::store::open::DATABASE_FILE;
use crate::store::restore::restore_locked;
use crate::update::rollback_keep::{KEPT_BINARY, KEPT_DIR, KEPT_RECORD, Kept, copy_binary};
use crate::update::service::UPDATE_DIR;

/* a tampered record must not aim elsewhere */
fn checked_target(binary: &Path) -> Result<PathBuf, String> {
    let named = binary.file_name().is_some_and(|name| name == KEPT_BINARY);

    if !binary.is_absolute() || !named {
        return Err(format!(
            "the kept record names {}, not an installed markhor",
            binary.display()
        ));
    }

    Ok(binary.to_path_buf())
}

fn remove_stale(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
    }
}

fn remove_staged(path: &Path) {
    if let Err(error) = remove_stale(path) {
        tracing::warn!(%error, "cannot remove the staged binary");
    }
}

/* database first: a newer binary migrates forward */
pub fn roll_back(data_dir: &Path) -> Result<String, String> {
    let held = lock_data_dir(data_dir)
        .map_err(|error| format!("{error}; stop that server before rolling back"))?;
    let kept_dir = data_dir.join(UPDATE_DIR).join(KEPT_DIR);
    let kept: Kept = read_private_json(&kept_dir.join(KEPT_RECORD))?
        .ok_or("no previous version is kept; nothing to roll back")?;

    let target = checked_target(&kept.binary)?;
    let staged = target.with_file_name(format!(".{KEPT_BINARY}.rollback-{}", std::process::id()));

    remove_stale(&staged)?;
    copy_binary(&kept_dir.join(KEPT_BINARY), &staged)?;

    let restored = match restore_locked(data_dir, &kept_dir.join(DATABASE_FILE), &held) {
        Ok(restored) => restored,
        Err(error) => {
            remove_staged(&staged);

            return Err(error);
        }
    };

    if let Err(error) = fs::rename(&staged, &target) {
        remove_staged(&staged);

        return Err(format!(
            "restored the database but cannot put back {}: {error}; run markhor rollback again",
            target.display()
        ));
    }

    let previous = restored.previous.map_or_else(
        || "there was no current database".to_owned(),
        |path| format!("the replaced database is kept at {}", path.display()),
    );

    Ok(format!(
        "rolled back to {} at {}; {previous}. Start the server again",
        kept.version,
        target.display()
    ))
}
