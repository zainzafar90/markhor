use std::ffi::OsString;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Component, Path, PathBuf};

use markhor_adapter_claude::default_config_root;
use markhor_adapter_codex::default_home;
use markhor_adapter_pi::PiDirs;
use markhor_contract::account::{FoundFolder, config_env_var};
use markhor_contract::harness::Harness;
use markhor_contract::ids::AccountId;

use crate::op_error::OpError;

pub const ACCOUNTS_DIR: &str = "accounts";

const ACCOUNT_HARNESSES: [Harness; 3] = [Harness::Claude, Harness::Codex, Harness::Pi];

pub fn default_folder(
    harness: Harness,
    env: Option<OsString>,
    home: Option<OsString>,
) -> Option<PathBuf> {
    match harness {
        Harness::Claude => default_config_root(env, home),
        Harness::Codex => default_home(env, home),
        Harness::Pi => PiDirs::new(env, None, home).agent,
        Harness::Opencode | Harness::Cursor | Harness::Acp | Harness::Fake => None,
    }
}

fn live_default(harness: Harness) -> Option<PathBuf> {
    let var = config_env_var(harness)?;

    default_folder(harness, std::env::var_os(var), std::env::var_os("HOME"))
}

pub fn owned_folder(data_dir: &Path, harness: Harness, id: AccountId) -> PathBuf {
    data_dir
        .join(ACCOUNTS_DIR)
        .join(harness.as_str())
        .join(id.to_string())
}

/* empty, owner-only; nothing is ever copied in */
pub fn create_owned(folder: &Path) -> Result<(), OpError> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
        .map_err(|error| {
            OpError::Persistence(format!("account folder {}: {error}", folder.display()))
        })
}

/* real, absolute, never the live default */
pub fn check_existing(
    text: &str,
    harness: Harness,
    default: Option<&Path>,
) -> Result<PathBuf, OpError> {
    let path = Path::new(text);

    if !path.is_absolute() || text.chars().any(char::is_control) {
        return Err(OpError::invalid(
            "the folder must be an absolute path with no control characters",
        ));
    }

    refuse_symlinks(path)?;

    let real = std::fs::canonicalize(path)
        .map_err(|_| OpError::invalid("that folder does not exist on this machine"))?;

    if !real.is_dir() {
        return Err(OpError::invalid("that path is not a folder"));
    }

    std::fs::read_dir(&real).map_err(|_| OpError::invalid("the server cannot read that folder"))?;

    let default_real = default.and_then(|dir| std::fs::canonicalize(dir).ok());

    if default_real.as_deref() == Some(real.as_path()) {
        return Err(OpError::invalid(format!(
            "that is {}'s own login folder; the Default account already uses it",
            harness.as_str()
        )));
    }

    Ok(real)
}

/* lstat each part; never follow a link */
fn refuse_symlinks(path: &Path) -> Result<(), OpError> {
    let mut walked = PathBuf::new();

    for part in path.components() {
        if part == Component::ParentDir {
            return Err(OpError::invalid("the folder path may not contain .."));
        }

        walked.push(part);

        let meta = std::fs::symlink_metadata(&walked)
            .map_err(|_| OpError::invalid("that folder does not exist on this machine"))?;

        if meta.file_type().is_symlink() {
            return Err(OpError::invalid(format!(
                "{} is a symlink; give the real folder path",
                walked.display()
            )));
        }
    }

    Ok(())
}

pub fn check_existing_live(text: &str, harness: Harness) -> Result<PathBuf, OpError> {
    check_existing(text, harness, live_default(harness).as_deref())
}

pub fn found_folders(data_dir: &Path, known: &[AccountId]) -> Result<Vec<FoundFolder>, OpError> {
    let mut found = Vec::new();

    for harness in ACCOUNT_HARNESSES {
        let dir = data_dir.join(ACCOUNTS_DIR).join(harness.as_str());
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(OpError::Persistence(format!(
                    "accounts folder {}: {error}",
                    dir.display()
                )));
            }
        };

        for entry in entries {
            let entry = entry.map_err(|error| {
                OpError::Persistence(format!("accounts folder {}: {error}", dir.display()))
            })?;
            let name = entry.file_name();
            let named = name
                .to_str()
                .and_then(|text| uuid::Uuid::parse_str(text).ok());

            if let Some(id) = named.map(AccountId)
                && !known.contains(&id)
            {
                found.push(FoundFolder {
                    harness,
                    folder: entry.path().display().to_string(),
                });
            }
        }
    }

    found.sort_by(|a, b| a.folder.cmp(&b.folder));

    Ok(found)
}

#[cfg(test)]
#[path = "account-folder-tests.rs"]
mod tests;
