use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

pub const SYSTEM_APPS: &str = "/Applications";

fn writable(dir: &Path) -> bool {
    let Ok(path) = CString::new(dir.as_os_str().as_bytes()) else {
        return false;
    };

    /* SAFETY: path is NUL-terminated */
    unsafe { libc::access(path.as_ptr(), libc::W_OK) == 0 }
}

/* install.sh picks the system folder when writable */
fn apps_dir(home: &Path, system: &Path) -> PathBuf {
    match writable(system) {
        true => system.to_path_buf(),
        false => home.join("Applications"),
    }
}

/* (incoming copy, folder the installer writes into) */
pub fn installer_writes(home: &Path, package: &Path, system: &Path) -> Vec<(PathBuf, PathBuf)> {
    let unpacked = package.join("markhor");
    let app = unpacked.join("Markhor.app");
    let mut writes = vec![
        (unpacked.join("markhor"), home.join(".local/bin")),
        (unpacked.join("web"), home.join(".local/share/markhor")),
    ];

    if cfg!(target_os = "macos") && app.is_dir() {
        writes.push((app, apps_dir(home, system)));
    }

    writes
}

/* the installer creates absent folders */
pub fn nearest_existing(dir: &Path) -> &Path {
    dir.ancestors()
        .find(|ancestor| ancestor.exists())
        .unwrap_or(Path::new("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_goes_where_the_installer_puts_it() {
        let home = tempfile::tempdir().unwrap();
        let system = tempfile::tempdir().unwrap();
        let package = home.path().join("package");

        std::fs::create_dir_all(package.join("markhor/Markhor.app")).unwrap();

        let writes = installer_writes(home.path(), &package, system.path());
        let user_apps = installer_writes(home.path(), &package, &home.path().join("none"));

        assert_eq!(writes[1].1, home.path().join(".local/share/markhor"));

        if cfg!(target_os = "macos") {
            assert_eq!(writes.len(), 3);
            assert_eq!(writes[2].1, system.path());
            assert_eq!(user_apps[2].1, home.path().join("Applications"));
        } else {
            assert_eq!(writes.len(), 2);
        }
    }

    #[test]
    fn an_absent_folder_is_measured_on_its_parent() {
        let home = tempfile::tempdir().unwrap();

        assert_eq!(
            nearest_existing(&home.path().join("Applications/x")),
            home.path()
        );
    }
}
