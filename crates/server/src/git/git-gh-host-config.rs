use std::path::Path;
use std::process::{Command, Stdio};

use crate::git::gh_host::configured_host_ok;
use crate::git::remote_url::host_and_path;

/* restart loses pins; remote names host */
pub fn remote_host(dir: &Path) -> Option<String> {
    let output = Command::new("git")
        .args(["config", "--get-regexp", r"^remote\..*\.(url|gh-resolved)$"])
        .current_dir(dir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    host_in_config(&String::from_utf8_lossy(&output.stdout))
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
