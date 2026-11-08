/* ported from T3 Code (MIT): packages/provider-core/src/server/instanceEnvironment.ts */
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::account::config_env_var;
use crate::harness::Harness;

/* a child process never expands ~ itself */
pub fn resolve_home(value: Option<&OsStr>, user_home: Option<&OsStr>) -> Option<PathBuf> {
    let path = Path::new(value.filter(|value| !value.is_empty())?);

    match path.strip_prefix("~") {
        Ok(rest) => {
            let home = user_home.filter(|home| !home.is_empty())?;

            Some(PathBuf::from(home).join(rest))
        }
        Err(_) => Some(path.to_path_buf()),
    }
}

/* only place the home variable is set */
pub fn spawn_home_env(
    harness: Harness,
    account_dir: Option<&Path>,
    inherited: Option<&OsStr>,
    user_home: Option<&OsStr>,
) -> Option<(&'static str, OsString)> {
    let var = config_env_var(harness)?;

    if let Some(dir) = account_dir {
        return Some((var, dir.as_os_str().to_owned()));
    }

    let inherited = inherited?;
    let resolved = resolve_home(Some(inherited), user_home)?;

    (resolved.as_os_str() != inherited).then(|| (var, resolved.into_os_string()))
}

pub fn process_home_env(
    harness: Harness,
    account_dir: Option<&Path>,
) -> Option<(&'static str, OsString)> {
    let inherited = config_env_var(harness).and_then(std::env::var_os);

    spawn_home_env(
        harness,
        account_dir,
        inherited.as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(value: &str) -> Option<&OsStr> {
        Some(OsStr::new(value))
    }

    #[test]
    fn a_tilde_expands_and_an_unresolved_value_is_skipped() {
        assert_eq!(resolve_home(os("~/c"), os("/h")), Some("/h/c".into()));
        assert_eq!(resolve_home(os("~"), os("/h")), Some("/h".into()));
        assert_eq!(resolve_home(os("/abs"), None), Some("/abs".into()));
        assert_eq!(resolve_home(os("~/c"), None), None);
        assert_eq!(resolve_home(os("~/c"), os("")), None);
        assert_eq!(resolve_home(os(""), os("/h")), None);
        assert_eq!(resolve_home(None, os("/h")), None);
    }

    #[test]
    fn an_account_folder_wins_over_the_inherited_value() {
        let dir = Path::new("/accounts/a");
        let set = spawn_home_env(Harness::Codex, Some(dir), os("~/x"), os("/h"));

        assert_eq!(set, Some(("CODEX_HOME", OsString::from("/accounts/a"))));
    }

    #[test]
    fn only_an_inherited_tilde_is_rewritten() {
        let tilde = spawn_home_env(Harness::Claude, None, os("~/c"), os("/h"));
        let absolute = spawn_home_env(Harness::Claude, None, os("/c"), os("/h"));
        let unresolved = spawn_home_env(Harness::Claude, None, os("~/c"), None);
        let unset = spawn_home_env(Harness::Claude, None, None, os("/h"));

        assert_eq!(tilde, Some(("CLAUDE_CONFIG_DIR", OsString::from("/h/c"))));
        assert_eq!(absolute, None);
        assert_eq!(unresolved, None);
        assert_eq!(unset, None);
    }

    #[test]
    fn a_harness_without_a_home_variable_sets_nothing() {
        let set = spawn_home_env(Harness::Opencode, None, os("~/x"), os("/h"));

        assert_eq!(set, None);
    }
}
