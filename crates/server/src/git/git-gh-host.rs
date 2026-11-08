/* ported from T3 Code (MIT): packages/source-control-github/src/server/GitHubCredentials.ts, GitHubPullRequestApi.ts */
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use tokio::process::Command;

use crate::git::command::Tool;

const DOTCOM: &str = "github.com";
const MAX_PINNED: usize = 256;

static PINNED: Mutex<Option<HashMap<PathBuf, String>>> = Mutex::new(None);

fn plain_host(host: &str) -> bool {
    host.split('.').all(|label| {
        !label.is_empty()
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    })
}

/* github.com, an enterprise cloud subdomain, or the GH_HOST value */
pub fn host_ok(host: &str, configured: Option<&str>) -> bool {
    let host = host.to_ascii_lowercase();

    if !plain_host(&host) {
        return false;
    }

    host == DOTCOM
        || host.ends_with(".ghe.com")
        || configured.is_some_and(|name| name.trim().eq_ignore_ascii_case(&host))
}

pub fn configured_host_ok(host: &str) -> bool {
    host_ok(host, std::env::var("GH_HOST").ok().as_deref())
}

/* older enterprise servers lack isRequired */
pub fn asks_required(host: &str) -> bool {
    host.eq_ignore_ascii_case(DOTCOM)
}

/* gh gets the host the remote named, never the server's own */
pub fn pin(dir: &Path, host: &str) {
    let mut guard = PINNED.lock().unwrap_or_else(PoisonError::into_inner);
    let table = guard.get_or_insert_with(HashMap::new);

    if asks_required(host) {
        table.remove(dir);

        return;
    }

    if table.len() >= MAX_PINNED && !table.contains_key(dir) {
        table.clear();
    }

    table.insert(dir.to_path_buf(), host.to_ascii_lowercase());
}

pub fn pinned(dir: &Path) -> Option<String> {
    let guard = PINNED.lock().unwrap_or_else(PoisonError::into_inner);

    guard.as_ref().and_then(|table| table.get(dir).cloned())
}

pub fn with_host(tool: Tool, dir: &Path, mut command: Command) -> Command {
    if let (Tool::Gh, Some(host)) = (tool, pinned(dir)) {
        command.env("GH_HOST", host);
    }

    command
}

/* the required flag is asked only on github.com */
pub fn checks_query(dir: &Path, query: &str) -> String {
    match pinned(dir) {
        None => query.to_owned(),
        Some(_) => query.replace(" isRequired(pullRequestNumber:$number)", ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host_of(command: &Command) -> Option<String> {
        command
            .as_std()
            .get_envs()
            .find(|(key, _)| *key == "GH_HOST")
            .and_then(|(_, value)| value.map(|text| text.to_string_lossy().into_owned()))
    }

    #[test]
    fn dotcom_enterprise_cloud_and_the_configured_host_pass() {
        assert!(host_ok("GitHub.com", None));
        assert!(host_ok("acme.ghe.com", None));
        assert!(host_ok("git.acme.internal", Some("Git.Acme.Internal")));
        assert!(!host_ok("git.acme.internal", None));
    }

    #[test]
    fn lookalikes_ports_and_bare_ghe_fail() {
        for host in [
            "ghe.com",
            "github.com.evil.example",
            "evil.com#.ghe.com",
            "evil.com/.ghe.com",
            "github.com:8443",
            "..ghe.com",
            "",
        ] {
            assert!(!host_ok(host, Some("other.example")), "{host}");
        }
    }

    #[test]
    fn only_dotcom_asks_for_the_required_flag() {
        assert!(asks_required("github.com"));
        assert!(!asks_required("acme.ghe.com"));
    }

    #[test]
    fn a_pinned_host_reaches_gh_and_dotcom_clears_it() {
        let dir = Path::new("/pin-test-a");

        pin(dir, "acme.ghe.com");
        assert_eq!(
            host_of(&with_host(Tool::Gh, dir, Command::new("gh"))).as_deref(),
            Some("acme.ghe.com")
        );
        assert_eq!(
            host_of(&with_host(Tool::Git, dir, Command::new("git"))),
            None
        );

        pin(dir, "github.com");
        assert_eq!(host_of(&with_host(Tool::Gh, dir, Command::new("gh"))), None);
    }

    #[test]
    fn the_checks_query_drops_the_required_flag_off_dotcom() {
        let dir = Path::new("/pin-test-b");
        let query =
            "a isRequired(pullRequestNumber:$number)} b isRequired(pullRequestNumber:$number)}";

        pin(dir, "acme.ghe.com");
        assert_eq!(checks_query(dir, query), "a} b}");
        pin(dir, "github.com");
        assert_eq!(checks_query(dir, query), query);
    }
}
