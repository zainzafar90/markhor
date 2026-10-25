use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub const AGENT_DIR_ENV: &str = "PI_CODING_AGENT_DIR";
pub const SESSION_DIR_ENV: &str = "PI_CODING_AGENT_SESSION_DIR";

/* where pi keeps state; None when unknowable */
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PiDirs {
    pub agent: Option<PathBuf>,
    pub sessions: Option<PathBuf>,
    pub home: Option<PathBuf>,
}

impl PiDirs {
    pub fn new(
        agent: Option<OsString>,
        sessions: Option<OsString>,
        home: Option<OsString>,
    ) -> Self {
        let present = |value: Option<OsString>| value.filter(|v| !v.is_empty()).map(PathBuf::from);
        let home = present(home);
        let agent = present(agent).or_else(|| home.as_ref().map(|home| home.join(".pi/agent")));

        Self {
            agent,
            sessions: present(sessions),
            home,
        }
    }

    pub fn from_env() -> Self {
        Self::new(
            std::env::var_os(AGENT_DIR_ENV),
            std::env::var_os(SESSION_DIR_ENV),
            std::env::var_os("HOME"),
        )
    }

    /* env, then project and global settings, then default */
    pub fn session_dir(&self, cwd: &Path) -> Result<PathBuf, String> {
        if let Some(dir) = &self.sessions {
            return Ok(dir.clone());
        }

        let agent = self.agent.as_ref().ok_or("pi's folder is not known")?;

        for settings in [cwd.join(".pi/settings.json"), agent.join("settings.json")] {
            if let Some(dir) = configured_dir(&settings)? {
                return Ok(self.expanded(&dir, cwd));
            }
        }

        Ok(agent.join("sessions").join(encoded(cwd)))
    }

    fn expanded(&self, dir: &str, cwd: &Path) -> PathBuf {
        let home_relative = dir.strip_prefix("~/").or((dir == "~").then_some(""));

        match (home_relative, &self.home) {
            (Some(rest), Some(home)) => home.join(rest),
            _ => cwd.join(dir),
        }
    }
}

/* pi names files <time>_<id>.jsonl */
pub fn find_session(dir: &Path, id: &str) -> io::Result<Option<PathBuf>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };

    let suffix = format!("_{id}.jsonl");

    for entry in entries {
        let path = entry?.path();
        let named = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(&suffix));

        if named && path.is_file() {
            return Ok(Some(path));
        }
    }

    Ok(None)
}

fn encoded(cwd: &Path) -> String {
    let text = cwd.display().to_string();
    let bare = text.strip_prefix('/').unwrap_or(&text);

    format!("--{}--", bare.replace(['/', '\\', ':'], "-"))
}

fn configured_dir(settings: &Path) -> Result<Option<String>, String> {
    let bytes = match std::fs::read(settings) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("could not read pi settings: {}", error.kind())),
    };

    let value: Value =
        serde_json::from_slice(&bytes).map_err(|_| "pi settings are not valid JSON".to_owned())?;

    Ok(value
        .get("sessionDir")
        .and_then(Value::as_str)
        .map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_folder_encodes_the_cwd_like_pi() {
        let dirs = PiDirs::new(None, None, Some("/h".into()));
        let dir = dirs.session_dir(Path::new("/nonexistent/a:b/c")).unwrap();

        assert_eq!(
            dir,
            PathBuf::from("/h/.pi/agent/sessions/--nonexistent-a-b-c--")
        );
    }

    #[test]
    fn env_and_settings_override_the_default() {
        let root = tempfile::TempDir::new().unwrap();
        let cwd = root.path().join("work");
        let agent = root.path().join("agent");

        std::fs::create_dir_all(cwd.join(".pi")).unwrap();
        std::fs::create_dir_all(&agent).unwrap();

        let env = PiDirs::new(None, Some("/env/sessions".into()), None);
        let dirs = PiDirs::new(Some(agent.clone().into()), None, Some("/h".into()));

        assert_eq!(
            env.session_dir(&cwd).unwrap(),
            PathBuf::from("/env/sessions")
        );

        std::fs::write(agent.join("settings.json"), r#"{"sessionDir":"~/s"}"#).unwrap();
        assert_eq!(dirs.session_dir(&cwd).unwrap(), PathBuf::from("/h/s"));

        std::fs::write(cwd.join(".pi/settings.json"), r#"{"sessionDir":"local"}"#).unwrap();
        assert_eq!(dirs.session_dir(&cwd).unwrap(), cwd.join("local"));

        std::fs::write(cwd.join(".pi/settings.json"), "{").unwrap();
        assert!(dirs.session_dir(&cwd).is_err());
    }

    #[test]
    fn sessions_are_found_by_id_suffix() {
        let root = tempfile::TempDir::new().unwrap();
        let file = root.path().join("2026-10-25T10-00-00-000Z_abc.jsonl");

        std::fs::write(&file, "").unwrap();

        assert_eq!(find_session(root.path(), "abc").unwrap(), Some(file));
        assert_eq!(find_session(root.path(), "bc").unwrap(), None);
        assert_eq!(
            find_session(&root.path().join("none"), "abc").unwrap(),
            None
        );
    }
}
