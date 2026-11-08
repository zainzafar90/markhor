use std::path::Path;

use crate::git::command::ToolError;
use crate::git::gh_host::{configured_host_ok, pin};
use crate::git::remote_url::host_and_path;
use crate::git::repo::git;
use crate::op_error::OpError;

/* gh never infers the repo */
#[derive(Debug, Clone, Copy)]
pub struct Scope<'a> {
    pub dir: &'a Path,
    pub repo: &'a str,
}

impl Scope<'_> {
    /* repo in key: changed remote misses */
    pub fn key(&self, number: u64) -> String {
        format!("{}\n{}\n{number}", self.repo, self.dir.display())
    }
}

/* plain parts only; joins into api paths */
pub fn repo_ok(repo: &str) -> bool {
    let plain = |part: &str| {
        !part.is_empty()
            && !part.starts_with('.')
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    };

    repo.split_once('/')
        .is_some_and(|(owner, name)| plain(owner) && plain(name))
}

pub fn host_and_repo_of_remote(url: &str) -> Option<(String, String)> {
    let (host, path) = host_and_path(url.trim())?;

    if !configured_host_ok(host) {
        return None;
    }

    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);

    repo_ok(path).then(|| (host.to_ascii_lowercase(), path.to_owned()))
}

pub fn repo_of_remote(url: &str) -> Option<String> {
    host_and_repo_of_remote(url).map(|(_, repo)| repo)
}

fn not_github() -> OpError {
    OpError::invalid(
        "this project's remote is not a GitHub repository (github.com), so it has no pull requests here",
    )
}

/* origin, else the only remote */
async fn remote_name(dir: &Path) -> Result<String, OpError> {
    let listed = git(dir, &["remote"]).await?;
    let names: Vec<&str> = listed.lines().filter(|line| !line.is_empty()).collect();

    if names.contains(&"origin") {
        return Ok("origin".to_owned());
    }

    match names.as_slice() {
        [only] => Ok((*only).to_owned()),
        [] => Err(OpError::invalid("this project has no git remote")),
        _ => Err(OpError::invalid(
            "this project has several remotes and none is origin",
        )),
    }
}

pub async fn resolve_repo(dir: &Path) -> Result<String, OpError> {
    let url = match git(dir, &["remote", "get-url", "origin"]).await {
        Ok(url) => url,
        /* no origin: the remote listing names the failure */
        Err(ToolError::Failed(_)) => {
            let name = remote_name(dir).await?;

            git(dir, &["remote", "get-url", &name]).await?
        }
        Err(other) => return Err(other.into()),
    };

    let (host, repo) = host_and_repo_of_remote(&url).ok_or_else(not_github)?;

    pin(dir, &host);

    Ok(repo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usual_github_spellings_name_owner_and_repo() {
        for url in [
            "https://github.com/zain/site.git",
            "https://github.com/zain/site",
            "https://github.com/zain/site/",
            "https://user:ghp_tok@github.com/zain/site.git",
            "https://GitHub.com/zain/site",
            "git@github.com:zain/site.git",
            "ssh://git@github.com/zain/site.git",
            "https://acme.ghe.com/zain/site.git",
            "git@acme.ghe.com:zain/site.git",
            "  https://github.com/zain/site.git\n",
        ] {
            assert_eq!(repo_of_remote(url).as_deref(), Some("zain/site"), "{url}");
        }
    }

    #[test]
    fn a_lookalike_host_a_port_or_a_deeper_path_is_not_github() {
        for url in [
            "https://gitlab.com/zain/site.git",
            "https://github.com.evil.example/zain/site.git",
            "https://evil.example/github.com/zain/site.git",
            "https://evil.example/@github.com/zain/site.git",
            "git@github.com.evil.example:zain/site.git",
            "git@gitlab.com:zain/site.git",
            "https://github.com:8443/zain/site.git",
            "http://github.com/zain/site.git",
            "file:///srv/zain/site.git",
            "/srv/git/zain/site.git",
            "https://github.com/zain",
            "https://github.com/zain/site/extra",
            "https://github.com/../site",
            "https://github.com/zain/si te",
            "",
        ] {
            assert_eq!(repo_of_remote(url), None, "{url}");
        }
    }

    #[test]
    fn a_repo_name_is_owner_slash_name_of_plain_characters() {
        assert!(repo_ok("zain/site"));
        assert!(repo_ok("a.b/c_d-e"));
        assert!(!repo_ok("zain"));
        assert!(!repo_ok("zain/site/extra"));
        assert!(!repo_ok("../etc"));
        assert!(!repo_ok("zain/si te"));
        assert!(!repo_ok("/site"));
    }
}
