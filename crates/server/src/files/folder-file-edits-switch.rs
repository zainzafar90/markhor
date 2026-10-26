use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use crate::access::private_file::{read_private_json, write_private_json};
use crate::op_error::OpError;
use crate::sync::poison_lock::lock;

const FILE_NAME: &str = "file-edits.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    enabled: bool,
}

/* the per-environment Allow file edits switch; on until turned off */
pub struct FileEdits {
    path: PathBuf,
    enabled: AtomicBool,
    writing: Mutex<()>,
}

impl FileEdits {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(FILE_NAME);
        let stored: Option<Stored> = read_private_json(&path)?;

        Ok(Self {
            path,
            enabled: AtomicBool::new(stored.is_none_or(|stored| stored.enabled)),
            writing: Mutex::new(()),
        })
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Acquire)
    }

    /* saved first, so a failed write leaves the old setting live */
    pub fn set(&self, enabled: bool) -> Result<(), OpError> {
        let _turn = lock(&self.writing);

        write_private_json(&self.path, &Stored { enabled })
            .map_err(|error| OpError::Persistence(format!("cannot save the switch: {error}")))?;
        self.enabled.store(enabled, Ordering::Release);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_are_on_until_someone_turns_them_off() {
        let dir = tempfile::tempdir().unwrap();

        assert!(FileEdits::load(dir.path()).unwrap().enabled());
    }

    #[test]
    fn off_survives_a_restart_and_on_again_does_too() {
        let dir = tempfile::tempdir().unwrap();
        let first = FileEdits::load(dir.path()).unwrap();

        first.set(false).unwrap();

        assert!(!first.enabled());
        assert!(!FileEdits::load(dir.path()).unwrap().enabled());

        first.set(true).unwrap();

        assert!(FileEdits::load(dir.path()).unwrap().enabled());
    }

    #[test]
    fn a_damaged_switch_file_stops_the_start_instead_of_turning_edits_on() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE_NAME);

        std::fs::write(&path, "{\"enabled\": \"maybe\"}").unwrap();
        std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o600))
            .unwrap();

        assert!(FileEdits::load(dir.path()).is_err());
    }

    #[test]
    fn a_failed_save_keeps_the_old_setting() {
        let dir = tempfile::tempdir().unwrap();
        let edits = FileEdits::load(&dir.path().join("missing")).unwrap();

        assert!(edits.set(false).is_err());
        assert!(edits.enabled());
    }
}
