use std::path::Path;
use std::time::Duration;

use crate::git::command::{READ_STEP, Tool, ToolError, run_pinless};
use crate::git::gh_host::{configured_host_ok, pin, pinned};
use crate::git::remote_url::host_and_path;

/* restart loses pins; remote names host */
pub async fn remote_host(dir: &Path) -> Result<Option<String>, ToolError> {
    remote_host_within(dir, READ_STEP).await
}

async fn remote_host_within(dir: &Path, timeout: Duration) -> Result<Option<String>, ToolError> {
    let args = ["config", "--get-regexp", r"^remote\..*\.(url|gh-resolved)$"];
    let output = run_pinless(Tool::Git, dir, &args, timeout).await?;

    Ok(host_in_config(&output.stdout))
}

/* gh commands run against the pinned host */
pub async fn ensure_host(tool: Tool, dir: &Path) -> Result<(), ToolError> {
    if tool != Tool::Gh || pinned(dir).is_some() {
        return Ok(());
    }

    if let Some(host) = remote_host(dir).await? {
        pin(dir, &host);
    }

    Ok(())
}

/* mark, then origin, else only remote */
pub fn host_in_config(config: &str) -> Option<String> {
    let mut urls: Vec<(&str, &str)> = Vec::new();
    let mut marked: Vec<&str> = Vec::new();

    for line in config.lines() {
        let Some((key, value)) = line.trim().split_once(char::is_whitespace) else {
            continue;
        };
        let Some(rest) = key.strip_prefix("remote.") else {
            continue;
        };

        if let Some(name) = rest.strip_suffix(".gh-resolved") {
            marked.push(name);
        } else if let Some(name) = rest.strip_suffix(".url") {
            urls.push((name, value.trim()));
        }
    }

    let url_of = |name: &str| {
        urls.iter()
            .find(|(known, _)| *known == name)
            .map(|pair| pair.1)
    };
    let url = match (marked.as_slice(), urls.as_slice()) {
        ([name], _) => url_of(name),
        (_, [(_, only)]) => Some(*only),
        _ => url_of("origin"),
    }?;
    let (host, _) = host_and_path(url).filter(|(host, _)| configured_host_ok(host))?;

    Some(host.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_non_github_remote_yields_its_host() {
        let config = "remote.origin.url git@acme.ghe.com:z/r.git\n";

        assert_eq!(host_in_config(config).as_deref(), Some("acme.ghe.com"));
    }

    #[test]
    fn the_mark_wins_over_origin_and_lookalikes_yield_nothing() {
        let config = "remote.origin.url https://github.com/z/r\n\
            remote.up.url https://acme.ghe.com/z/r\n\
            remote.up.gh-resolved base\n";

        assert_eq!(host_in_config(config).as_deref(), Some("acme.ghe.com"));
        assert_eq!(
            host_in_config("remote.origin.url https://gitlab.com/z/r"),
            None
        );
        assert_eq!(host_in_config(""), None);
    }
}

#[cfg(test)]
mod hang_tests {
    use std::ffi::CString;
    use std::time::Duration;

    use super::*;
    use crate::git::command::ToolError;

    fn git(dir: &Path, args: &[&str]) {
        let status = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .status()
            .unwrap();

        assert!(status.success());
    }

    #[tokio::test]
    async fn a_config_that_never_answers_times_out_instead_of_blocking() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("stuck");

        git(dir.path(), &["init", "-q"]);

        let name = CString::new(fifo.to_str().unwrap()).unwrap();

        /* SAFETY: name is a valid nul-terminated path */
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        git(
            dir.path(),
            &["config", "include.path", fifo.to_str().unwrap()],
        );

        let found = remote_host_within(dir.path(), Duration::from_millis(300)).await;

        assert!(matches!(found, Err(ToolError::Timeout(_))), "{found:?}");
    }
}
