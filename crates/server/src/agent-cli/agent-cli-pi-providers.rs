use std::collections::HashMap;
use std::path::{Path, PathBuf};

use markhor_adapter_pi::{AGENT_DIR_ENV, PiDirs};
use serde::de::IgnoredAny;
use tokio::io::AsyncReadExt;

use crate::agent_cli::spec::PI_PROVIDERS;

const AUTH_CAP: u64 = 64 * 1024;
const MAX_NAMES: usize = 16;
const MAX_NAME_LEN: usize = 64;

/* names become command arguments */
fn is_safe(name: &str) -> bool {
    let mut chars = name.chars();

    name.len() <= MAX_NAME_LEN
        && chars
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/* top-level key names only; values are skipped unread */
pub fn auth_provider_names(text: &str) -> Vec<String> {
    if text.len() as u64 > AUTH_CAP {
        return Vec::new();
    }

    let Ok(entries) = serde_json::from_str::<HashMap<String, IgnoredAny>>(text) else {
        return Vec::new();
    };

    let mut names: Vec<String> = entries.into_keys().filter(|name| is_safe(name)).collect();

    names.sort();
    names.truncate(MAX_NAMES);

    names
}

/* the fixed list first, then any other name in the file */
pub fn providers_to_check(auth_text: Option<&str>) -> Vec<String> {
    let mut all: Vec<String> = PI_PROVIDERS.iter().map(|name| (*name).to_owned()).collect();

    for name in auth_text.map(auth_provider_names).unwrap_or_default() {
        if !all.contains(&name) {
            all.push(name);
        }
    }

    all
}

fn auth_file(env: &[(&str, &Path)]) -> Option<PathBuf> {
    let account = env
        .iter()
        .find(|(var, _)| *var == AGENT_DIR_ENV)
        .map(|(_, folder)| folder.as_os_str().to_owned());
    let agent = account.or_else(|| std::env::var_os(AGENT_DIR_ENV));
    let dirs = PiDirs::new(agent, None, std::env::var_os("HOME"));

    dirs.agent.map(|dir| dir.join("auth.json"))
}

/* a missing or unreadable file means the fixed list alone */
pub async fn read_auth_text(env: &[(&str, &Path)]) -> Option<String> {
    let file = tokio::fs::File::open(auth_file(env)?).await.ok()?;
    let mut text = String::new();

    /* one byte past the cap marks oversized */
    file.take(AUTH_CAP + 1)
        .read_to_string(&mut text)
        .await
        .ok()?;

    Some(text)
}

#[cfg(test)]
#[path = "agent-cli-pi-providers-tests.rs"]
mod tests;
