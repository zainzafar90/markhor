use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{State, Webview};

use crate::shell::settings::{home, load};
use crate::shell::state::Shell;
use crate::window::cli_shim_plan::{
    COMMAND_NAME, Entry, ShimState, classify, install_allowed, path_hint, pick_bin_dir,
    remove_allowed,
};
use crate::window::prefs::page_only;

#[derive(Debug, Serialize)]
pub struct ShimView {
    pub state: ShimState,
    pub link: PathBuf,
    pub binary: PathBuf,
    pub path_hint: Option<String>,
}

fn read_entry(link: &Path) -> Result<Entry, String> {
    match fs::symlink_metadata(link) {
        Ok(meta) if meta.file_type().is_symlink() => fs::read_link(link)
            .map(Entry::Symlink)
            .map_err(|error| format!("cannot read {}: {error}", link.display())),
        Ok(_) => Ok(Entry::Other),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Entry::Missing),
        Err(error) => Err(format!("cannot look at {}: {error}", link.display())),
    }
}

struct Spot {
    link: PathBuf,
    binary: PathBuf,
    on_path: bool,
    home: PathBuf,
}

fn locate(shell: &Shell) -> Result<Spot, String> {
    let home = home()?;
    let binary = load(&shell.settings_path)?.local_server.binary;
    let path_var = std::env::var("PATH").unwrap_or_default();
    let (dir, on_path) = pick_bin_dir(&path_var, &home);

    Ok(Spot {
        link: dir.join(COMMAND_NAME),
        binary,
        on_path,
        home,
    })
}

fn view(spot: &Spot) -> Result<ShimView, String> {
    let entry = read_entry(&spot.link)?;
    let state = classify(&spot.link, &entry, &spot.binary);
    let dir = spot.link.parent().unwrap_or(&spot.home);
    let hint = (!spot.on_path).then(|| path_hint(dir, &spot.home));

    Ok(ShimView {
        state,
        link: spot.link.clone(),
        binary: spot.binary.clone(),
        path_hint: hint,
    })
}

fn install(spot: &Spot) -> Result<(), String> {
    if !spot.binary.is_file() {
        return Err(format!("no Markhor binary at {}", spot.binary.display()));
    }

    let entry = read_entry(&spot.link)?;
    let source = fs::canonicalize(&spot.binary)
        .map_err(|error| format!("cannot resolve {}: {error}", spot.binary.display()))?;

    if classify(&spot.link, &entry, &spot.binary) == ShimState::Installed
        || fs::canonicalize(&spot.link).is_ok_and(|resolved| resolved == source)
    {
        return Ok(());
    }

    install_allowed(&entry, &spot.binary)?;

    if let Some(dir) = spot.link.parent() {
        fs::create_dir_all(dir)
            .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    }

    if entry != Entry::Missing {
        fs::remove_file(&spot.link)
            .map_err(|error| format!("cannot replace {}: {error}", spot.link.display()))?;
    }

    symlink(&spot.binary, &spot.link)
        .map_err(|error| format!("cannot link {}: {error}", spot.link.display()))
}

fn remove(spot: &Spot) -> Result<(), String> {
    remove_allowed(&read_entry(&spot.link)?, &spot.binary)?;
    fs::remove_file(&spot.link)
        .map_err(|error| format!("cannot remove {}: {error}", spot.link.display()))
}

fn checked(webview: &Webview, shell: &Shell) -> Result<Spot, String> {
    page_only(webview, shell)?;
    locate(shell)
}

#[tauri::command]
pub fn cli_shim_state(webview: Webview, shell: State<'_, Shell>) -> Result<ShimView, String> {
    view(&checked(&webview, &shell)?)
}

#[tauri::command]
pub fn cli_shim_install(webview: Webview, shell: State<'_, Shell>) -> Result<ShimView, String> {
    let spot = checked(&webview, &shell)?;

    install(&spot)?;
    view(&spot)
}

#[tauri::command]
pub fn cli_shim_remove(webview: Webview, shell: State<'_, Shell>) -> Result<ShimView, String> {
    let spot = checked(&webview, &shell)?;

    remove(&spot)?;
    view(&spot)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("markhor-shim-{name}-{}", std::process::id()));

        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    fn spot(dir: &Path) -> Spot {
        let binary = dir.join("markhor-real");

        fs::write(&binary, "x").expect("writes");

        Spot {
            link: dir.join("bin/markhor"),
            binary,
            on_path: true,
            home: dir.to_owned(),
        }
    }

    #[test]
    fn install_then_remove_round_trips() {
        let spot = spot(&scratch("trip"));

        install(&spot).expect("installs");
        assert_eq!(view(&spot).expect("view").state, ShimState::Installed);
        install(&spot).expect("again is fine");
        remove(&spot).expect("removes");
        assert_eq!(view(&spot).expect("view").state, ShimState::NotInstalled);
    }

    #[test]
    fn a_foreign_file_is_left_alone() {
        let spot = spot(&scratch("foreign"));

        fs::create_dir_all(spot.link.parent().expect("dir")).expect("mkdir");
        fs::write(&spot.link, "mine").expect("writes");

        assert!(install(&spot).is_err());
        assert!(remove(&spot).is_err());
        assert_eq!(fs::read_to_string(&spot.link).expect("reads"), "mine");
    }

    #[test]
    fn a_link_already_resolving_to_the_binary_is_kept() {
        let dir = fs::canonicalize(scratch("same")).expect("canonical");
        let mut spot = spot(&dir);
        let real = spot.binary.clone();
        let other = dir.join("other-name");

        symlink(&real, &other).expect("links");
        fs::create_dir_all(dir.join("bin")).expect("mkdir");
        symlink(&other, &spot.link).expect("links");

        install(&spot).expect("no change");
        assert_eq!(fs::read_link(&spot.link).expect("link"), other);

        spot.binary = spot.link.clone();
        install(&spot).expect("self is fine");
        assert_eq!(fs::read_link(&spot.link).expect("link"), other);
        assert_eq!(fs::read_to_string(&real).expect("reads"), "x");
    }
}
