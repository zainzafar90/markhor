/* host and path only, so https and ssh forms of one repo match */
pub fn remote_key(url: &str) -> Option<String> {
    let url = url.trim();
    let (authority, path) = split_url(url)?;
    let host = authority
        .rsplit('@')
        .next()
        .unwrap_or(authority)
        .split(':')
        .next()
        .unwrap_or(authority)
        .to_ascii_lowercase();
    let path = path
        .trim_matches('/')
        .trim_end_matches(".git")
        .trim_end_matches('/');

    if path.is_empty() {
        return None;
    }

    match host.is_empty() {
        true => Some(path.to_owned()),
        false => Some(format!("{host}/{path}")),
    }
}

fn split_url(url: &str) -> Option<(&str, &str)> {
    if let Some((scheme, rest)) = url.split_once("://") {
        if scheme == "file" {
            return Some(("", rest));
        }

        return rest.split_once('/');
    }

    /* scp form: user@host:owner/repo */
    if !url.starts_with('/')
        && let Some((authority, path)) = url.split_once(':')
        && !authority.contains('/')
    {
        return Some((authority, path));
    }

    /* a plain path, for a local bare remote */
    url.starts_with('/').then_some(("", url))
}

#[cfg(test)]
mod tests {
    use super::remote_key;

    #[test]
    fn https_ssh_and_scp_forms_of_one_repo_share_a_key() {
        let keys: Vec<_> = [
            "https://github.com/z/markhor.git",
            "ssh://git@github.com/z/markhor",
            "git@GitHub.com:z/markhor.git",
            "https://user:token@github.com:443/z/markhor/",
        ]
        .into_iter()
        .map(remote_key)
        .collect();

        assert!(
            keys.iter()
                .all(|key| key.as_deref() == Some("github.com/z/markhor"))
        );
    }

    #[test]
    fn different_repos_and_hosts_never_share_a_key() {
        assert_ne!(
            remote_key("https://github.com/z/markhor"),
            remote_key("https://github.com/z/other")
        );
        assert_ne!(
            remote_key("https://github.com/z/markhor"),
            remote_key("https://gitlab.com/z/markhor")
        );
    }

    #[test]
    fn a_local_path_keys_by_the_path_and_an_empty_one_has_no_key() {
        assert_eq!(remote_key("/srv/remote.git"), Some("srv/remote".to_owned()));
        assert_eq!(remote_key(""), None);
        assert_eq!(remote_key("https://github.com/"), None);
    }
}
