use std::path::{Path, PathBuf};

pub struct DefaultDataDir {
    pub path: PathBuf,
    pub legacy: bool,
}

pub fn default_data_dir(home: &Path) -> DefaultDataDir {
    let current = home.join(".markhor");
    let legacy = home.join(".zenro");

    if !current.exists() && legacy.exists() {
        return DefaultDataDir {
            path: legacy,
            legacy: true,
        };
    }

    DefaultDataDir {
        path: current,
        legacy: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_home_gets_the_markhor_folder() {
        let home = tempfile::tempdir().unwrap();
        let dir = default_data_dir(home.path());

        assert_eq!(dir.path, home.path().join(".markhor"));
        assert!(!dir.legacy);
    }

    #[test]
    fn an_existing_zenro_folder_is_used_in_place() {
        let home = tempfile::tempdir().unwrap();

        std::fs::create_dir(home.path().join(".zenro")).unwrap();

        let dir = default_data_dir(home.path());

        assert_eq!(dir.path, home.path().join(".zenro"));
        assert!(dir.legacy);
    }

    #[test]
    fn the_markhor_folder_wins_when_both_exist() {
        let home = tempfile::tempdir().unwrap();

        std::fs::create_dir(home.path().join(".zenro")).unwrap();
        std::fs::create_dir(home.path().join(".markhor")).unwrap();

        let dir = default_data_dir(home.path());

        assert_eq!(dir.path, home.path().join(".markhor"));
        assert!(!dir.legacy);
    }
}
