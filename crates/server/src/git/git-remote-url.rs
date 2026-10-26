/* the path after an exact github.com host, or none */
pub fn path_on_github(url: &str) -> Option<&str> {
    let on_github = |authority: &str| {
        authority
            .rsplit('@')
            .next()
            .is_some_and(|host| host.eq_ignore_ascii_case("github.com"))
    };

    if let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("ssh://"))
    {
        let (authority, path) = rest.split_once('/')?;

        return on_github(authority).then_some(path);
    }

    if url.contains("://") {
        return None;
    }

    let (authority, path) = url.split_once(':')?;

    on_github(authority).then(|| path.trim_start_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::path_on_github;

    #[test]
    fn only_the_exact_github_host_has_a_path() {
        assert_eq!(path_on_github("git@github.com:z/r.git"), Some("z/r.git"));
        assert!(path_on_github("https://github.com.evil.example/z/r").is_none());
        assert!(path_on_github("https://evil.example/github.com/z/r").is_none());
    }
}
