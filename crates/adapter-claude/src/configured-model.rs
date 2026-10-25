use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::Deserialize;

const MODEL_ENV: &str = "ANTHROPIC_MODEL";

#[cfg(target_os = "macos")]
const MANAGED_DIR: &str = "/Library/Application Support/ClaudeCode";

#[cfg(not(target_os = "macos"))]
const MANAGED_DIR: &str = "/etc/claude-code";

/* settings can hold secrets: read model only */
#[derive(Deserialize)]
struct ModelOnly {
    model: Option<String>,
}

struct SettingsRoots<'a> {
    managed: &'a Path,
    user: Option<&'a Path>,
    cwd: &'a Path,
}

pub fn native_configured_model(cwd: &Path, config_root: Option<&Path>) -> Option<String> {
    configured_model(std::env::var_os(MODEL_ENV), &native_roots(cwd, config_root))
}

/* managed first, user last */
pub fn native_settings_files(cwd: &Path, config_root: Option<&Path>) -> Vec<PathBuf> {
    settings_files(&native_roots(cwd, config_root))
}

fn native_roots<'a>(cwd: &'a Path, config_root: Option<&'a Path>) -> SettingsRoots<'a> {
    SettingsRoots {
        managed: Path::new(MANAGED_DIR),
        user: config_root,
        cwd,
    }
}

/* Claude 2.1.310 order: env, managed, local, project, user */
fn configured_model(env_model: Option<OsString>, roots: &SettingsRoots) -> Option<String> {
    let from_env = env_model
        .and_then(|value| value.into_string().ok())
        .filter(|value| !value.is_empty());

    if from_env.is_some() {
        return from_env;
    }

    settings_files(roots)
        .iter()
        .find_map(|path| settings_model(path))
}

fn settings_files(roots: &SettingsRoots) -> Vec<PathBuf> {
    let project = roots.cwd.join(".claude");
    let mut files = vec![
        roots.managed.join("managed-settings.json"),
        project.join("settings.local.json"),
        project.join("settings.json"),
    ];

    if let Some(user) = roots.user {
        files.push(user.join("settings.json"));
    }

    files
}

fn settings_model(path: &Path) -> Option<String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::warn!(path = %path.display(), kind = ?error.kind(), "claude settings unreadable");

            return None;
        }
    };

    match serde_json::from_str::<ModelOnly>(&text) {
        Ok(settings) => settings.model.filter(|model| !model.is_empty()),
        Err(_) => {
            tracing::warn!(path = %path.display(), "claude settings model unparseable, skipped");

            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Home {
        root: tempfile::TempDir,
    }

    impl Home {
        fn new() -> Self {
            Self {
                root: tempfile::TempDir::new().unwrap(),
            }
        }

        fn dir(&self, name: &str) -> PathBuf {
            self.root.path().join(name)
        }

        fn write(&self, file: &str, json: &str) {
            let path = self.dir(file);

            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, json).unwrap();
        }

        fn resolve(&self, env_model: Option<&str>) -> Option<String> {
            let managed = self.dir("managed");
            let user = self.dir("user");
            let cwd = self.dir("work");
            let roots = SettingsRoots {
                managed: &managed,
                user: Some(&user),
                cwd: &cwd,
            };

            configured_model(env_model.map(OsString::from), &roots)
        }
    }

    #[test]
    fn nothing_configured_leaves_claude_on_its_own_default() {
        assert_eq!(Home::new().resolve(None), None);
        assert_eq!(Home::new().resolve(Some("")), None);
    }

    #[test]
    fn anthropic_model_env_beats_every_settings_file() {
        let home = Home::new();

        home.write("managed/managed-settings.json", r#"{"model":"opus"}"#);

        assert_eq!(home.resolve(Some("haiku")), Some("haiku".to_owned()));
    }

    #[test]
    fn each_settings_file_beats_the_ones_below_it() {
        let home = Home::new();

        home.write(
            "user/settings.json",
            r#"{"model":"haiku","apiKeyHelper":"x"}"#,
        );
        assert_eq!(home.resolve(None), Some("haiku".to_owned()));

        home.write("work/.claude/settings.json", r#"{"model":"sonnet"}"#);
        assert_eq!(home.resolve(None), Some("sonnet".to_owned()));

        home.write("work/.claude/settings.local.json", r#"{"model":"opus"}"#);
        assert_eq!(home.resolve(None), Some("opus".to_owned()));

        home.write("managed/managed-settings.json", r#"{"model":"fable"}"#);
        assert_eq!(home.resolve(None), Some("fable".to_owned()));
    }

    #[test]
    fn a_file_without_a_valid_model_falls_through_to_the_next() {
        let home = Home::new();

        home.write("user/settings.json", r#"{"model":"haiku"}"#);
        home.write("work/.claude/settings.json", r#"{"permissions":{}}"#);
        home.write("work/.claude/settings.local.json", "not json");

        assert_eq!(home.resolve(None), Some("haiku".to_owned()));
    }
}
