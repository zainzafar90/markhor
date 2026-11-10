use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::server::origin::origin_of;

pub const SETTINGS_FILE: &str = "desktop-settings.json";
static PARTIALS: AtomicU64 = AtomicU64::new(0);
const SETTINGS_ENV: &str = "MARKHOR_DESKTOP_SETTINGS";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedServer {
    pub name: String,
    pub url: String,
}

/* opt-in, off unless allowed */
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LocalServer {
    pub allowed: bool,
    pub binary: PathBuf,
    pub web_dir: PathBuf,
    pub bind: String,
    pub data_dir: Option<PathBuf>,
    pub harnesses: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DesktopSettings {
    pub servers: Vec<SavedServer>,
    pub last_server: Option<String>,
    pub use_launchd_agent: bool,
    pub local_server: LocalServer,
    pub global_shortcut: Option<String>,
    pub confirm_quit: bool,
    pub quit_twice: bool,
    pub spellcheck: bool,
    /* auth change: needs Zain's OK before default on */
    pub keychain_tokens: bool,
}

pub fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".to_owned())
}

impl Default for LocalServer {
    fn default() -> Self {
        /* setup refuses to start without HOME */
        let home = home().unwrap_or_default();

        Self {
            allowed: false,
            binary: home.join(".local/bin/markhor"),
            web_dir: home.join(".local/share/markhor/web"),
            bind: "127.0.0.1:7420".to_owned(),
            data_dir: None,
            harnesses: vec!["claude".to_owned()],
        }
    }
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            servers: vec![SavedServer {
                name: "This Mac".to_owned(),
                url: "http://127.0.0.1:7420".to_owned(),
            }],
            last_server: None,
            use_launchd_agent: true,
            local_server: LocalServer::default(),
            global_shortcut: None,
            confirm_quit: true,
            quit_twice: false,
            spellcheck: true,
            keychain_tokens: false,
        }
    }
}

pub fn settings_path(config_dir: &Path) -> PathBuf {
    markhor_contract::env_names::var_os(SETTINGS_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| config_dir.join(SETTINGS_FILE))
}

pub fn validate(settings: &DesktopSettings) -> Result<(), String> {
    for server in &settings.servers {
        origin_of(&server.url).map_err(|error| format!("servers: {error}"))?;
    }

    if let Some(last) = &settings.last_server {
        origin_of(last).map_err(|error| format!("last_server: {error}"))?;
    }

    settings
        .local_server
        .bind
        .parse::<std::net::SocketAddr>()
        .map_err(|_| {
            format!(
                "local_server.bind {} must be IP:PORT",
                settings.local_server.bind
            )
        })?;

    Ok(())
}

pub fn load(path: &Path) -> Result<DesktopSettings, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let settings = DesktopSettings::default();

            save(path, &settings)?;
            return Ok(settings);
        }
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    let settings: DesktopSettings = serde_json::from_str(&text)
        .map_err(|error| format!("{} is not valid: {error}", path.display()))?;

    validate(&settings).map_err(|error| format!("{}: {error}", path.display()))?;

    Ok(settings)
}

pub fn save(path: &Path, settings: &DesktopSettings) -> Result<(), String> {
    let text = serde_json::to_string_pretty(settings)
        .map_err(|error| format!("cannot encode settings: {error}"))?;

    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    }

    let partial = path.with_extension(format!(
        "json.{}.{}.new",
        std::process::id(),
        PARTIALS.fetch_add(1, Ordering::Relaxed)
    ));

    fs::write(&partial, text)
        .and_then(|()| fs::rename(&partial, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(&partial);
        })
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_keychain_is_off() {
        let settings = DesktopSettings::default();

        assert_eq!(validate(&settings), Ok(()));
        assert!(!settings.keychain_tokens);
        assert!(!settings.local_server.allowed);
    }

    #[test]
    fn an_older_file_gets_quit_and_spelling_defaults() {
        let loaded: DesktopSettings =
            serde_json::from_str(r#"{"global_shortcut": "Alt+K"}"#).expect("older file parses");

        assert!(loaded.confirm_quit && loaded.spellcheck);
    }

    #[test]
    fn missing_file_writes_defaults_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("markhor-desktop-{}", std::process::id()));
        let path = dir.join(SETTINGS_FILE);
        let _ = fs::remove_file(&path);

        assert_eq!(load(&path), Ok(DesktopSettings::default()));
        assert_eq!(load(&path), Ok(DesktopSettings::default()));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_bad_server_urls_and_unknown_keys() {
        let mut settings = DesktopSettings::default();
        settings.servers[0].url = "ftp://example.com".to_owned();

        assert!(validate(&settings).is_err());
        assert!(serde_json::from_str::<DesktopSettings>(r#"{"tokens": []}"#).is_err());
    }
}
