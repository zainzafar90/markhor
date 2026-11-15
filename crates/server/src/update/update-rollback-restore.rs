use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::access::private_file::{read_private_json, write_private_json};
use crate::store::lock::lock_data_dir;
use crate::store::open::DATABASE_FILE;
use crate::store::restore::{restore_locked, sync_dir};
use crate::update::attempt::settle_rotation;
use crate::update::rollback_keep::{KEPT_BINARY, KEPT_DIR, KEPT_RECORD, Kept, copy_binary};
use crate::update::service::UPDATE_DIR;
use crate::update::version::built_release;

/* rollback runs as the installed binary */
fn installed_binary() -> Result<PathBuf, String> {
    std::env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|error| format!("cannot find the installed markhor: {error}"))
}

/* a tampered record must not aim elsewhere */
fn check_target(recorded: &Path, installed: &Path) -> Result<(), String> {
    let refused = |detail: String| {
        format!(
            "the kept record names {}, not the installed {} ({detail}); nothing was changed",
            recorded.display(),
            installed.display()
        )
    };
    let found = fs::canonicalize(recorded).map_err(|error| refused(error.to_string()))?;

    if found != installed {
        return Err(refused("a different file".to_owned()));
    }

    Ok(())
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

pub fn roll_back(data_dir: &Path) -> Result<String, String> {
    roll_back_installed(data_dir, &installed_binary()?, built_release())
}

/* a used copy would overwrite newer work */
pub const USED_MARK: &str = "rolled-back.json";

fn refuse_used(kept_dir: &Path) -> Result<(), String> {
    match read_private_json::<Kept>(&kept_dir.join(USED_MARK))? {
        Some(used) => Err(format!(
            "this server was already rolled back to {}; nothing newer is kept, and a second rollback \
             would overwrite work done since. Nothing was changed",
            used.version
        )),
        None => Ok(()),
    }
}

/* database first: a newer binary migrates forward */
pub fn roll_back_installed(
    data_dir: &Path,
    installed: &Path,
    current: Option<&str>,
) -> Result<String, String> {
    let held = lock_data_dir(data_dir)
        .map_err(|error| format!("{error}; stop that server before rolling back"))?;
    let update_dir = data_dir.join(UPDATE_DIR);

    settle_rotation(&update_dir, current)?;

    let kept_dir = update_dir.join(KEPT_DIR);

    refuse_used(&kept_dir)?;

    let kept: Kept = read_private_json(&kept_dir.join(KEPT_RECORD))?
        .ok_or("no previous version is kept; nothing to roll back")?;

    check_target(&kept.binary, installed)?;

    let staged =
        installed.with_file_name(format!(".{KEPT_BINARY}.rollback-{}", std::process::id()));

    remove_stale(&staged)?;
    copy_binary(&kept_dir.join(KEPT_BINARY), &staged)?;

    let restored = match restore_locked(data_dir, &kept_dir.join(DATABASE_FILE), &held) {
        Ok(restored) => restored,
        Err(error) => {
            remove_staged(&staged);

            return Err(error);
        }
    };

    if let Err(error) = fs::rename(&staged, installed) {
        remove_staged(&staged);

        return Err(format!(
            "restored the database but cannot put back {}: {error}; run markhor rollback again",
            installed.display()
        ));
    }

    let binary_dir = installed
        .parent()
        .ok_or("the installed markhor has no folder")?;

    sync_dir(binary_dir)?;
    write_private_json(&kept_dir.join(USED_MARK), &kept)?;
    sync_dir(&kept_dir)?;

    let previous = restored.previous.map_or_else(
        || "there was no current database".to_owned(),
        |path| format!("the replaced database is kept at {}", path.display()),
    );

    Ok(format!(
        "rolled back to {} at {}; {previous}. Start the server again",
        kept.version,
        installed.display()
    ))
}
