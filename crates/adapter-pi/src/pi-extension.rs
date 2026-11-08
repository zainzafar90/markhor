use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;

use markhor_contract::adapter::AdapterError;

pub const GUARD_TITLE: &str = "markhor.reference-write";
pub const GUARD_COMMAND: &str = "markhor-reference-guard";

const GUARD_SOURCE: &str = include_str!("../extension/reference-guard.ts");
const GUARD_FILE: &str = "reference-guard.ts";

/* private per-turn folder, removed on drop */
pub struct GuardExtension {
    dir: PathBuf,
}

impl GuardExtension {
    pub fn write() -> Result<Self, AdapterError> {
        let dir = std::env::temp_dir().join(format!("markhor-pi-{}", uuid::Uuid::now_v7()));
        let failed = |error: std::io::Error| {
            AdapterError::Spawn(format!("could not write the pi reference guard: {error}"))
        };

        DirBuilder::new().mode(0o700).create(&dir).map_err(failed)?;

        let guard = Self { dir };

        std::fs::write(guard.path(), GUARD_SOURCE).map_err(failed)?;

        Ok(guard)
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join(GUARD_FILE)
    }
}

impl Drop for GuardExtension {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.dir) {
            tracing::warn!(dir = %self.dir.display(), %error, "could not remove pi guard folder");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guard_lives_in_a_private_folder_until_dropped() {
        use std::os::unix::fs::PermissionsExt;

        let guard = GuardExtension::write().unwrap();
        let path = guard.path();
        let folder = path.parent().unwrap().to_path_buf();
        let mode = folder.metadata().unwrap().permissions().mode() & 0o777;

        assert_eq!(std::fs::read_to_string(&path).unwrap(), GUARD_SOURCE);
        assert!(GUARD_SOURCE.contains(GUARD_TITLE));
        assert!(GUARD_SOURCE.contains(GUARD_COMMAND));
        assert_eq!(mode, 0o700);

        drop(guard);

        assert!(!folder.exists());
    }
}
