use std::path::Path;

use crate::shell::settings::LocalServer;

/* swaps a saved old default once the new target exists; custom paths stay */
pub fn migrate_old_defaults(local: &mut LocalServer, home: &Path) {
    swap(&mut local.binary, home, ".local/bin/zenro", ".local/bin/markhor");
    swap(&mut local.web_dir, home, ".local/share/zenro/web", ".local/share/markhor/web");
}

fn swap(path: &mut std::path::PathBuf, home: &Path, old: &str, new: &str) {
    if *path == home.join(old) && home.join(new).exists() {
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

    fn home_with(files: &[&str]) -> PathBuf {
        let home = std::env::temp_dir().join(format!("markhor-paths-{}", std::process::id()));

        for file in files {
            std::fs::create_dir_all(home.join(file).parent().unwrap()).unwrap();
            std::fs::write(home.join(file), "").unwrap();
        }
        home
    }

    #[test]
    fn the_known_old_defaults_move_when_the_new_ones_exist() {
        let home = home_with(&[".local/bin/markhor", ".local/share/markhor/web/index.html"]);
        let mut local = saved(
            &home.join(".local/bin/zenro").to_string_lossy(),
            &home.join(".local/share/zenro/web").to_string_lossy(),
        );

        migrate_old_defaults(&mut local, &home);
        assert_eq!(local.binary, home.join(".local/bin/markhor"));
        assert_eq!(local.web_dir, home.join(".local/share/markhor/web"));
        std::fs::remove_dir_all(&home).ok();
    }

    #[test]
    fn old_defaults_stay_while_the_new_targets_are_missing() {
        let mut local = saved("/nohome/.local/bin/zenro", "/nohome/.local/share/zenro/web");

        migrate_old_defaults(&mut local, Path::new("/nohome"));
        assert_eq!(local.binary, PathBuf::from("/nohome/.local/bin/zenro"));
        assert_eq!(local.web_dir, PathBuf::from("/nohome/.local/share/zenro/web"));
    }

    #[test]
    fn custom_paths_are_kept() {
        let mut local = saved("/opt/zenro", "/srv/web");

        migrate_old_defaults(&mut local, Path::new("/h"));
        assert_eq!(local.binary, PathBuf::from("/opt/zenro"));
        assert_eq!(local.web_dir, PathBuf::from("/srv/web"));
    }
}
