use std::path::{Path, PathBuf};

use serde::Serialize;

pub const COMMAND_NAME: &str = "markhor";

/* what sits at the link path now */
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Missing,
    Symlink(PathBuf),
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ShimState {
    NotInstalled,
    Installed,
    Elsewhere { target: PathBuf },
    Blocked,
}

/* first PATH dir inside home; else ~/.local/bin */
pub fn pick_bin_dir(path_var: &str, home: &Path) -> (PathBuf, bool) {
    let found = std::env::split_paths(path_var)
        .find(|dir| dir.is_absolute() && dir.starts_with(home) && dir != home);

    match found {
        Some(dir) => (dir, true),
        None => (home.join(".local/bin"), false),
    }
}

pub fn classify(link: &Path, entry: &Entry, binary: &Path) -> ShimState {
    match entry {
        Entry::Missing => ShimState::NotInstalled,
        Entry::Symlink(target) if target == binary => ShimState::Installed,
        Entry::Symlink(target) => ShimState::Elsewhere {
            target: target.clone(),
        },
        Entry::Other if link == binary => ShimState::Installed,
        Entry::Other => ShimState::Blocked,
    }
}

/* ours: points at our binary or a file named markhor */
pub fn is_ours(entry: &Entry, binary: &Path) -> bool {
    matches!(entry, Entry::Symlink(target)
        if target == binary || target.file_name().is_some_and(|n| n == COMMAND_NAME))
}

pub fn install_allowed(entry: &Entry, binary: &Path) -> Result<(), String> {
    match entry {
        Entry::Missing => Ok(()),
        entry if is_ours(entry, binary) => Ok(()),
        Entry::Symlink(target) => Err(format!(
            "the command already links to {}; remove that first",
            target.display()
        )),
        Entry::Other => Err("a file named markhor is already there; not touching it".to_owned()),
    }
}

pub fn remove_allowed(entry: &Entry, binary: &Path) -> Result<(), String> {
    match entry {
        Entry::Missing => Err("the command is not installed".to_owned()),
        entry if is_ours(entry, binary) => Ok(()),
        _ => Err("that is not a link Markhor made; not removing it".to_owned()),
    }
}

pub fn path_hint(dir: &Path, home: &Path) -> String {
    let shown = match dir.strip_prefix(home) {
        Ok(rest) => format!("$HOME/{}", rest.display()),
        Err(_) => dir.display().to_string(),
    };

    format!("export PATH=\"{shown}:$PATH\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIN: &str = "/Users/z/.local/share/markhor/markhor";

    fn link() -> PathBuf {
        PathBuf::from("/Users/z/bin/markhor")
    }

    #[test]
    fn picks_first_dir_under_home_else_local_bin() {
        let home = Path::new("/Users/z");

        assert_eq!(
            pick_bin_dir("/usr/bin:/Users/z/bin:/Users/z/.cargo/bin", home),
            (PathBuf::from("/Users/z/bin"), true)
        );
        assert_eq!(
            pick_bin_dir("/usr/bin:/usr/local/bin:rel", home),
            (PathBuf::from("/Users/z/.local/bin"), false)
        );
        assert!(!pick_bin_dir("/Users/z", home).1);
    }

    #[test]
    fn classifies_each_entry() {
        let bin = Path::new(BIN);

        assert_eq!(
            classify(&link(), &Entry::Missing, bin),
            ShimState::NotInstalled
        );
        assert_eq!(
            classify(&link(), &Entry::Symlink(bin.to_owned()), bin),
            ShimState::Installed
        );
        assert!(matches!(
            classify(&link(), &Entry::Symlink("/opt/markhor".into()), bin),
            ShimState::Elsewhere { .. }
        ));
        assert_eq!(classify(&link(), &Entry::Other, bin), ShimState::Blocked);
        assert_eq!(classify(bin, &Entry::Other, bin), ShimState::Installed);
    }

    #[test]
    fn never_overwrites_or_removes_what_is_not_ours() {
        let bin = Path::new(BIN);
        let stale = Entry::Symlink("/old/markhor".into());
        let foreign = Entry::Symlink("/opt/tool".into());

        assert!(install_allowed(&Entry::Missing, bin).is_ok());
        assert!(install_allowed(&stale, bin).is_ok());
        assert!(install_allowed(&foreign, bin).is_err());
        assert!(install_allowed(&Entry::Other, bin).is_err());
        assert!(remove_allowed(&stale, bin).is_ok());
        assert!(remove_allowed(&foreign, bin).is_err());
        assert!(remove_allowed(&Entry::Other, bin).is_err());
        assert!(remove_allowed(&Entry::Missing, bin).is_err());
    }

    #[test]
    fn hint_uses_home_when_inside_it() {
        let home = Path::new("/Users/z");

        assert_eq!(
            path_hint(Path::new("/Users/z/.local/bin"), home),
            "export PATH=\"$HOME/.local/bin:$PATH\""
        );
    }
}
