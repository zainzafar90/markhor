use std::path::Path;

use crate::shell::settings::LocalServer;

/* swaps a saved old default for the new one; custom paths stay */
pub fn migrate_old_defaults(local: &mut LocalServer, home: &Path) {
    swap(&mut local.binary, home, ".local/bin/zenro", ".local/bin/markhor");
    swap(&mut local.web_dir, home, ".local/share/zenro/web", ".local/share/markhor/web");
}

fn swap(path: &mut std::path::PathBuf, home: &Path, old: &str, new: &str) {
    if *path == home.join(old) {
        *path = home.join(new);
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn saved(binary: &str, web_dir: &str) -> LocalServer {
        LocalServer {
            binary: PathBuf::from(binary),
            web_dir: PathBuf::from(web_dir),
            ..LocalServer::default()
        }
    }

    #[test]
    fn the_known_old_defaults_move_to_the_new_ones() {
        let mut local = saved("/h/.local/bin/zenro", "/h/.local/share/zenro/web");

        migrate_old_defaults(&mut local, Path::new("/h"));
        assert_eq!(local.binary, PathBuf::from("/h/.local/bin/markhor"));
        assert_eq!(local.web_dir, PathBuf::from("/h/.local/share/markhor/web"));
    }

    #[test]
    fn custom_paths_are_kept() {
        let mut local = saved("/opt/zenro", "/srv/web");

        migrate_old_defaults(&mut local, Path::new("/h"));
        assert_eq!(local.binary, PathBuf::from("/opt/zenro"));
        assert_eq!(local.web_dir, PathBuf::from("/srv/web"));
    }
}
