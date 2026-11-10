use std::path::{Path, PathBuf};
use std::process::Command;

use tauri::{State, Url, Webview};

use crate::shell::state::Shell;
use crate::speech::commands::from_server_page;

fn is_this_mac(server_origin: &str) -> bool {
    Url::parse(server_origin)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .is_some_and(|host| matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]"))
}

pub fn check_folder(server_origin: &str, path: &str) -> Result<PathBuf, String> {
    if !is_this_mac(server_origin) {
        return Err("folders open only when the server runs on this Mac".to_owned());
    }

    let folder = Path::new(path);

    if !folder.is_absolute() || path.contains('\0') {
        return Err("that is not a folder path".to_owned());
    }

    if !folder.is_dir() {
        return Err("that folder does not exist".to_owned());
    }

    Ok(folder.to_owned())
}

/* -R reveals; bundles never launch */
fn reveal_command(folder: &Path) -> Command {
    let mut command = Command::new("/usr/bin/open");

    command.arg("-R").arg("--").arg(folder);

    command
}

#[tauri::command]
pub fn folder_reveal(
    webview: Webview,
    shell: State<'_, Shell>,
    path: String,
) -> Result<(), String> {
    if !from_server_page(&webview, &shell) {
        return Err("folders open only from Markhor's own page".to_owned());
    }

    let server = shell
        .server_origin()
        .ok_or_else(|| "no server is chosen".to_owned())?;
    let folder = check_folder(&server, &path)?;

    reveal_command(&folder)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("cannot open the folder: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCAL: &str = "http://127.0.0.1:7420";

    #[test]
    fn an_existing_absolute_folder_on_a_local_server_opens() {
        let dir = std::env::temp_dir();

        assert_eq!(check_folder(LOCAL, dir.to_str().unwrap()), Ok(dir));
    }

    #[test]
    fn a_remote_server_never_opens_a_local_folder() {
        for origin in ["http://100.64.0.9:7420", "https://evil.example"] {
            assert!(check_folder(origin, "/tmp").is_err(), "{origin}");
        }
    }

    #[test]
    fn relative_missing_and_file_paths_are_refused() {
        for path in [
            "tmp",
            "../tmp",
            "/no/such/markhor/folder",
            "/etc/hosts",
            "/tmp\0x",
        ] {
            assert!(check_folder(LOCAL, path).is_err(), "{path}");
        }
    }

    #[test]
    fn an_app_bundle_is_revealed_never_launched() {
        let command = reveal_command(Path::new("/Applications/Safari.app"));
        let args: Vec<_> = command.get_args().collect();

        assert_eq!(args, ["-R", "--", "/Applications/Safari.app"]);
    }

    #[test]
    fn the_command_is_wired_into_the_bridge_build_handler_and_capability() {
        let bridge = crate::window::bridge_source::PAGE_BRIDGE;
        let build = include_str!("../../build.rs");
        let app = include_str!("../desktop-app.rs");
        let connect = include_str!("../shell/server-attach.rs");

        assert!(bridge.contains("\"folder_reveal\""));
        assert!(build.contains("\"folder_reveal\""));
        assert!(app.contains("folder_reveal"));
        assert!(connect.contains("\"allow-folder-reveal\""));
    }
}
