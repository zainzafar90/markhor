use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use tauri::{State, Webview};

use crate::shell::state::Shell;
use crate::speech::commands::from_server_page;

/* id, command on PATH, macOS app bundle */
const KNOWN: [(&str, &str, &str); 3] = [
    ("vscode", "code", "Visual Studio Code.app"),
    ("cursor", "cursor", "Cursor.app"),
    ("zed", "zed", "Zed.app"),
];

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

/* no PATH means nothing is found */
fn on_path(command: &str, path: Option<&OsStr>) -> bool {
    path.is_some_and(|path| {
        std::env::split_paths(path).any(|dir| is_executable(&dir.join(command)))
    })
}

fn installed(path: Option<&OsStr>, app_dirs: &[PathBuf]) -> Vec<&'static str> {
    KNOWN
        .iter()
        .filter(|(_, command, bundle)| {
            on_path(command, path) || app_dirs.iter().any(|dir| dir.join(bundle).is_dir())
        })
        .map(|(id, _, _)| *id)
        .collect()
}

fn app_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/Applications")];

    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(Path::new(&home).join("Applications"));
    }

    dirs
}

#[tauri::command]
pub fn editors_installed(
    webview: Webview,
    shell: State<'_, Shell>,
) -> Result<Vec<&'static str>, String> {
    if !from_server_page(&webview, &shell) {
        return Err("editors are listed only to Markhor's own page".to_owned());
    }

    Ok(installed(std::env::var_os("PATH").as_deref(), &app_dirs()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("markhor-probe-{name}-{}", std::process::id()));

        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create scratch dir");

        fs::canonicalize(&dir).expect("canonicalise scratch dir")
    }

    fn write(dir: &Path, name: &str, mode: u32) {
        use std::os::unix::fs::PermissionsExt;

        let file = dir.join(name);

        fs::write(&file, "#!/bin/sh\n").expect("write fake command");
        fs::set_permissions(&file, fs::Permissions::from_mode(mode)).expect("set mode");
    }

    #[test]
    fn executables_on_path_are_found_and_plain_files_are_not() {
        let bin = scratch("path");

        write(&bin, "code", 0o755);
        write(&bin, "cursor", 0o644);

        let found = installed(Some(bin.as_os_str()), &[]);

        assert_eq!(found, ["vscode"]);
        fs::remove_dir_all(&bin).expect("clean up");
    }

    #[test]
    fn a_missing_path_finds_nothing() {
        assert!(installed(None, &[]).is_empty());
    }

    #[test]
    fn an_app_bundle_counts_without_a_path_command() {
        let apps = scratch("apps");

        fs::create_dir(apps.join("Zed.app")).expect("fake bundle");

        assert_eq!(installed(None, std::slice::from_ref(&apps)), ["zed"]);
        fs::remove_dir_all(&apps).expect("clean up");
    }

    #[test]
    fn the_command_is_wired_into_the_bridge_build_handler_and_capability() {
        let bridge = crate::window::bridge_source::PAGE_BRIDGE;
        let build = include_str!("../../build.rs");
        let app = include_str!("../desktop-app.rs");
        let connect = include_str!("../shell/server-attach.rs");

        assert!(bridge.contains("\"editors_installed\""));
        assert!(build.contains("\"editors_installed\""));
        assert!(app.contains("editors_installed"));
        assert!(connect.contains("\"allow-editors-installed\""));
    }
}
