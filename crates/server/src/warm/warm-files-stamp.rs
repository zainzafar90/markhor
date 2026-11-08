use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use markhor_adapter_claude::{BINARY_ENV, configured_binary, default_config_root, resolve_binary};
use markhor_contract::harness::Harness;

/* one slot per watched file; None is absent */
pub type FileStamp = Vec<Option<SystemTime>>;

/* parked agents never reread these files */
pub fn file_stamp(harness: Harness, cwd: &str, config_dir: Option<&Path>) -> FileStamp {
    match harness {
        Harness::Claude => stamp_of(&claude_files(cwd, config_dir)),
        _ => FileStamp::new(),
    }
}

fn claude_files(cwd: &str, config_dir: Option<&Path>) -> Vec<PathBuf> {
    let work = Path::new(cwd);
    let mut files = vec![
        work.join(".mcp.json"),
        work.join(".claude/settings.json"),
        work.join(".claude/settings.local.json"),
    ];

    files.extend(settings_file(config_dir));
    files.extend(binary_file());

    files
}

/* ~/.claude.json is rewritten every run, so never watched */
fn settings_file(config_dir: Option<&Path>) -> Option<PathBuf> {
    let env_dir: Option<OsString> = config_dir
        .map(|dir| dir.as_os_str().to_owned())
        .or_else(|| std::env::var_os("CLAUDE_CONFIG_DIR"));

    default_config_root(env_dir, std::env::var_os("HOME")).map(|root| root.join("settings.json"))
}

/* missing binary fails the spawn instead */
fn binary_file() -> Option<PathBuf> {
    let binary = configured_binary(None, std::env::var_os(BINARY_ENV));

    resolve_binary(&binary, std::env::var_os("PATH")).ok()
}

fn stamp_of(files: &[PathBuf]) -> FileStamp {
    files.iter().map(|file| modified(file)).collect()
}

fn modified(file: &Path) -> Option<SystemTime> {
    match std::fs::metadata(file).and_then(|meta| meta.modified()) {
        Ok(time) => Some(time),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => {
            tracing::warn!(file = %file.display(), %error, "could not stat a warm fingerprint file");

            None
        }
    }
}
