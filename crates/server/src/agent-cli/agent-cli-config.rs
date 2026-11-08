use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use markhor_contract::harness::Harness;

use crate::agent_cli::spec::MANAGED;

pub const PROBE_LIMIT: Duration = Duration::from_secs(5);
pub const UPDATE_LIMIT: Duration = Duration::from_secs(10 * 60);

/* where the newest release is looked up */
pub const NPM_REGISTRY: &str = "https://registry.npmjs.org";

const HOME_DIRS: [&str; 5] = [
    ".local/bin",
    ".claude/local",
    ".npm-global/bin",
    ".bun/bin",
    ".opencode/bin",
];
const SYSTEM_DIRS: [&str; 2] = ["/opt/homebrew/bin", "/usr/local/bin"];

/* read once at start */
#[derive(Clone)]
pub struct AgentCliConfig {
    pub path: Option<OsString>,
    pub overrides: HashMap<Harness, PathBuf>,
    pub usual_dirs: Vec<PathBuf>,
    pub probe_limit: Duration,
    pub update_limit: Duration,
    /* None: never look up the newest release */
    pub registry: Option<String>,
}

impl AgentCliConfig {
    pub fn from_process() -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let overrides = MANAGED
            .iter()
            .filter_map(|spec| {
                let value = std::env::var_os(spec.bin_env).filter(|value| !value.is_empty())?;

                Some((spec.harness, PathBuf::from(value)))
            })
            .collect();

        Self {
            path: std::env::var_os("PATH"),
            overrides,
            usual_dirs: usual_dirs(home.as_deref()),
            probe_limit: PROBE_LIMIT,
            update_limit: UPDATE_LIMIT,
            registry: Some(NPM_REGISTRY.to_owned()),
        }
    }
}

pub fn usual_dirs(home: Option<&std::path::Path>) -> Vec<PathBuf> {
    let under_home = home
        .into_iter()
        .flat_map(|home| HOME_DIRS.iter().map(move |dir| home.join(dir)));

    under_home
        .chain(SYSTEM_DIRS.iter().map(PathBuf::from))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn without_a_home_only_the_system_folders_are_searched() {
        let dirs = usual_dirs(None);

        assert_eq!(
            dirs,
            vec![
                PathBuf::from("/opt/homebrew/bin"),
                PathBuf::from("/usr/local/bin")
            ]
        );
    }

    #[test]
    fn the_home_folders_come_before_the_system_ones() {
        let dirs = usual_dirs(Some(Path::new("/h")));

        assert_eq!(dirs.first(), Some(&PathBuf::from("/h/.local/bin")));
        assert_eq!(dirs.last(), Some(&PathBuf::from("/usr/local/bin")));
        assert!(dirs.contains(&PathBuf::from("/h/.bun/bin")));
    }
}
