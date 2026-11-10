use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::access::private_file::{read_private_json, write_private_json};
use crate::store::restore::sync_dir;
use crate::update::rollback_keep::{restore_older, retire_older};
use crate::update::state::Install;

const ATTEMPT_FILE: &str = "attempt.json";
pub const PACKAGE_DIR: &str = "package";
pub const INSTALL_LOG: &str = "install.log";

/* survives the restart: did the update land? */
#[derive(Debug, Serialize, Deserialize)]
struct Attempt {
    target: String,
}

/* durable before the installer may replace us */
pub fn record(dir: &Path, target: &str) -> Result<(), String> {
    write_private_json(
        &dir.join(ATTEMPT_FILE),
        &Attempt {
            target: target.to_owned(),
        },
    )?;
    sync_dir(dir)
}

/* an unreadable record still blocks a new attempt */
pub fn pending(dir: &Path) -> bool {
    !matches!(
        read_private_json::<Attempt>(&dir.join(ATTEMPT_FILE)),
        Ok(None)
    )
}

pub fn clear(dir: &Path) {
    remove(&dir.join(ATTEMPT_FILE), |path| std::fs::remove_file(path));
}

fn remove(path: &Path, delete: fn(&Path) -> std::io::Result<()>) {
    match delete(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "cannot remove update leftovers")
        }
    }
}

/* drops the package; keeps the log */
pub fn remove_leftovers(dir: &Path) {
    remove(&dir.join(PACKAGE_DIR), |path| std::fs::remove_dir_all(path));

    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().ends_with(".tar.gz") {
            remove(&entry.path(), |path| std::fs::remove_file(path));
        }
    }
}

fn rotate(dir: &Path, current: Option<&str>) -> Result<Option<Attempt>, String> {
    let attempt = read_private_json::<Attempt>(&dir.join(ATTEMPT_FILE))?;

    match &attempt {
        Some(attempt) if current == Some(attempt.target.as_str()) => retire_older(dir)?,
        _ => restore_older(dir)?,
    }

    Ok(attempt)
}

/* drop the older copy once the update landed */
pub fn settle_rotation(dir: &Path, current: Option<&str>) -> Result<(), String> {
    rotate(dir, current).map(drop)
}

/* at startup: the last attempt's outcome */
pub fn settle(dir: &Path, current: Option<&str>) -> Install {
    remove_leftovers(dir);

    /* the record decides the next start too */
    let attempt = match rotate(dir, current) {
        Ok(attempt) => attempt,
        Err(error) => {
            tracing::error!(%error, "cannot settle the saved versions");

            return Install::Failed {
                message: format!(
                    "Could not settle the saved versions ({error}). Fix it, then restart Markhor"
                ),
            };
        }
    };

    clear(dir);

    let Some(attempt) = attempt else {
        return Install::Idle;
    };

    if current == Some(attempt.target.as_str()) {
        tracing::info!(version = attempt.target, "update installed");

        return Install::Updated {
            version: attempt.target,
        };
    }

    let log = dir.join(INSTALL_LOG);

    tracing::warn!(target = attempt.target, log = %log.display(), "update did not land");

    Install::Failed {
        message: format!(
            "The update to {} did not finish. See {}",
            attempt.target,
            log.display()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_start_reports_whether_the_update_landed() {
        let dir = tempfile::tempdir().unwrap();

        assert_eq!(settle(dir.path(), Some("v0.2.0")), Install::Idle);

        record(dir.path(), "v0.2.0").unwrap();
        assert_eq!(
            settle(dir.path(), Some("v0.2.0")),
            Install::Updated {
                version: "v0.2.0".into()
            }
        );
        assert_eq!(settle(dir.path(), Some("v0.2.0")), Install::Idle);

        record(dir.path(), "v0.2.0").unwrap();
        std::fs::create_dir(dir.path().join(PACKAGE_DIR)).unwrap();
        std::fs::write(dir.path().join("markhor-macos-universal.tar.gz"), b"x").unwrap();

        let Install::Failed { message } = settle(dir.path(), Some("v0.1.0")) else {
            panic!("an old version after the attempt is a failure");
        };

        assert!(message.starts_with("The update to v0.2.0 did not finish"));
        assert!(!dir.path().join(PACKAGE_DIR).exists());
        assert!(!dir.path().join("markhor-macos-universal.tar.gz").exists());
    }
}
