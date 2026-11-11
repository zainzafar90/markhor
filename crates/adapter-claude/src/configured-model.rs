/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts */
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::de::IgnoredAny;
use serde::Deserialize;

use crate::claude_settings_read::settings_text;
use crate::managed_source::select;

const MODEL_ENV: &str = "ANTHROPIC_MODEL";

#[cfg(target_os = "macos")]
const MANAGED_DIR: &str = "/Library/Application Support/ClaudeCode";

#[cfg(not(target_os = "macos"))]
const MANAGED_DIR: &str = "/etc/claude-code";

#[cfg(target_os = "macos")]
const MANAGED_PLIST: Option<&str> = Some(crate::managed_plist::PLIST_PATH);

#[cfg(not(target_os = "macos"))]
const MANAGED_PLIST: Option<&str> = None;

/* settings hold secrets: read model and thinking only */
#[derive(Deserialize)]
pub(crate) struct ModelOnly {
    pub(crate) model: Option<String>,
    #[serde(rename = "alwaysThinkingEnabled")]
    pub(crate) thinking: Option<bool>,
    pub(crate) env: Option<EnvModel>,
    #[serde(rename = "managedSourcesBehavior")]
    pub(crate) behavior: Option<String>,
    /* key names only; values are dropped */
    #[serde(flatten)]
    pub(crate) others: HashMap<String, Option<IgnoredAny>>,
}

#[derive(Deserialize)]
pub(crate) struct EnvModel {
    #[serde(rename = "ANTHROPIC_MODEL")]
    pub(crate) model: Option<String>,
}

struct SettingsRoots<'a> {
    managed: &'a Path,
    plist: Option<&'a Path>,
    user: Option<&'a Path>,
    cwd: &'a Path,
}

pub fn native_configured_model(cwd: &Path, config_root: Option<&Path>) -> Option<String> {
    configured_model(std::env::var_os(MODEL_ENV), &native_roots(cwd, config_root))
}

pub fn native_thinking_shown(cwd: &Path, config_root: Option<&Path>) -> bool {
    thinking_shown(&native_roots(cwd, config_root))
}

/* only an explicit false in settings disables it */
fn thinking_shown(roots: &SettingsRoots) -> bool {
    let selection = select(managed_groups(roots).iter().map(|group| read_all(group)));

    selection
        .active()
        .chain(&read_all(&unmanaged_files(roots)))
        .find_map(|file| file.thinking)
        .unwrap_or(true)
}

/* server-managed cache, managed files, user last */
pub fn native_settings_files(cwd: &Path, config_root: Option<&Path>) -> Vec<PathBuf> {
    settings_files(&native_roots(cwd, config_root))
}

fn native_roots<'a>(cwd: &'a Path, config_root: Option<&'a Path>) -> SettingsRoots<'a> {
    SettingsRoots {
        managed: Path::new(MANAGED_DIR),
        plist: MANAGED_PLIST.map(Path::new),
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

    let selection = select(managed_groups(roots).iter().map(|group| read_all(group)));
    let rest = read_all(&unmanaged_files(roots));
    let non_empty = |value: &Option<String>| value.clone().filter(|model| !model.is_empty());

    /* env merges per variable across admin sources */
    selection
        .admin
        .iter()
        .chain(&rest)
        .find_map(|file| file.env.as_ref().and_then(|env| non_empty(&env.model)))
        .or_else(|| {
            selection
                .active()
                .chain(&rest)
                .find_map(|file| non_empty(&file.model))
        })
}

fn settings_files(roots: &SettingsRoots) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = managed_groups(roots).into_iter().flatten().collect();

    files.extend(unmanaged_files(roots));

    files
}

fn managed_groups(roots: &SettingsRoots) -> Vec<Vec<PathBuf>> {
    let remote = roots.user.map(|user| user.join("remote-settings.json"));

    vec![
        remote.into_iter().collect(),
        roots.plist.map(Path::to_path_buf).into_iter().collect(),
        managed_files(roots.managed),
    ]
}

fn unmanaged_files(roots: &SettingsRoots) -> Vec<PathBuf> {
    let project = roots.cwd.join(".claude");
    let mut files = vec![project.join("settings.local.json")];

    files.extend(main_checkout(roots.cwd).map(|main| main.join(".claude/settings.local.json")));
    files.push(project.join("settings.json"));

    if let Some(user) = roots.user {
        files.push(user.join("settings.json"));
    }

    files
}

fn read_all(files: &[PathBuf]) -> Vec<ModelOnly> {
    files
        .iter()
        .filter_map(|path| read_settings(path))
        .collect()
}

/* later drop-ins win over base */
fn managed_files(managed: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(managed.join("managed-settings.d"))
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();

    files.sort();
    files.reverse();
    files.push(managed.join("managed-settings.json"));

    files
}

/* worktree .git file names main checkout */
fn main_checkout(cwd: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(cwd.join(".git")).ok()?;
    let git_dir = cwd.join(text.strip_prefix("gitdir:")?.trim());

    git_dir.ancestors().nth(3).map(Path::to_path_buf)
}

fn read_settings(path: &Path) -> Option<ModelOnly> {
    let text = settings_text(path)?;

    match serde_json::from_str::<ModelOnly>(&text) {
        Ok(settings) => Some(settings),
        Err(_) => {
            tracing::warn!(path = %path.display(), "claude settings model unparseable, skipped");

            None
        }
    }
}

#[cfg(test)]
#[path = "configured-model-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "configured-model-plist-tests.rs"]
mod plist_tests;

#[cfg(test)]
#[path = "configured-model-managed-tests.rs"]
mod managed_tests;
