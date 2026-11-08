fn host_of(authority: &str) -> &str {
    authority.rsplit('@').next().unwrap_or(authority)
}

/* host and path of an https, ssh or scp-style remote */
pub fn host_and_path(url: &str) -> Option<(&str, &str)> {
    if let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("ssh://"))
    {
        let (authority, path) = rest.split_once('/')?;

        return Some((host_of(authority), path));
    }

    if url.contains("://") {
        return None;
    }

    let (authority, path) = url.split_once(':')?;

    Some((host_of(authority), path.trim_start_matches('/')))
}

#[cfg(test)]
mod tests {
    use super::host_and_path;
    use crate::git::gh_host::host_ok;

    fn path_on(url: &str) -> Option<&str> {
        host_and_path(url)
            .filter(|(host, _)| host_ok(host, None))
            .map(|(_, path)| path)
    }

    #[test]
    fn only_the_exact_github_host_has_a_path() {
        assert_eq!(path_on("git@github.com:z/r.git"), Some("z/r.git"));
        assert!(path_on("https://github.com.evil.example/z/r").is_none());
        assert!(path_on("https://evil.example/github.com/z/r").is_none());
    }

    #[test]
    fn enterprise_cloud_hosts_have_a_path() {
        assert_eq!(path_on("https://acme.ghe.com/z/r.git"), Some("z/r.git"));
        assert_eq!(path_on("git@acme.ghe.com:z/r.git"), Some("z/r.git"));
        assert!(path_on("https://evil.com#.ghe.com/z/r").is_none());
        assert_eq!(
            host_and_path("ssh://git@acme.ghe.com/z/r"),
            Some(("acme.ghe.com", "z/r"))
        );
    }
}
