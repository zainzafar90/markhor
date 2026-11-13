use markhor_contract::harness::Harness;
use markhor_contract::reply::ErrorCode;

use crate::adapter_select::Adapters;
use crate::conversation::acp::refuse_bare_acp;
use crate::conversation::input::checked_title;
use crate::op_error::OpError;

const MAX_FOLDER_NAME: usize = 64;
const MAX_DISPLAY_NAME: usize = 100;
const MAX_URL: usize = 2048;

/* ^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$ */
pub fn folder_name(text: &str) -> Result<String, OpError> {
    let mut chars = text.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_alphanumeric());
    let rest_ok = chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));

    if !first_ok || !rest_ok || text.len() > MAX_FOLDER_NAME {
        return Err(OpError::invalid(
            "name must be 1 to 64 letters, digits, '.', '_' or '-', starting with a letter or digit",
        ));
    }

    Ok(text.to_owned())
}

pub fn display_name(text: &str) -> Result<String, OpError> {
    checked_title(text, MAX_DISPLAY_NAME)
        .map_err(|_| OpError::invalid("name must be 1 to 100 characters, no control characters"))
}

pub fn chosen_harness(adapters: &Adapters, harness: Option<Harness>) -> Result<Harness, OpError> {
    let harness = harness.unwrap_or(adapters.default_harness());

    refuse_bare_acp(harness, "a project default")?;

    enabled_harness(adapters, harness)
}

/* update only: acp needs its default agent */
pub fn enabled_harness(adapters: &Adapters, harness: Harness) -> Result<Harness, OpError> {
    if adapters.get(harness).is_none() {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            format!(
                "harness {} is not enabled on this server; nothing was stored",
                harness.as_str()
            ),
        ));
    }

    Ok(harness)
}

/* owner/repo becomes the full GitHub url */
pub fn clone_url(text: &str) -> Result<String, OpError> {
    let url = github_shorthand(text).unwrap_or_else(|| text.to_owned());

    checked_url(&url)?;

    Ok(url)
}

fn github_shorthand(text: &str) -> Option<String> {
    let (owner, repo) = text.split_once('/')?;
    let github_name = |part: &str| {
        part.chars().next().is_some_and(|c| c != '-' && c != '.')
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    };

    (github_name(owner) && github_name(repo)).then(|| format!("https://github.com/{owner}/{repo}"))
}

/* https://, ssh:// or user@host:path only */
fn checked_url(text: &str) -> Result<(), OpError> {
    let refused =
        || OpError::invalid("url must be https://, ssh://, user@host:path or GitHub owner/repo");

    if text.len() > MAX_URL
        || text.starts_with('-')
        || text.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(refused());
    }

    if let Some(rest) = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("ssh://"))
    {
        return match rest.split_once('/') {
            Some((host, path)) if !host.is_empty() && !path.is_empty() => Ok(()),
            _ => Err(refused()),
        };
    }

    let Some((user_host, path)) = text.split_once(':') else {
        return Err(refused());
    };
    let Some((user, host)) = user_host.split_once('@') else {
        return Err(refused());
    };
    let plain = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    };

    if !plain(user) || !plain(host) || path.is_empty() || path.starts_with('-') {
        return Err(refused());
    }

    Ok(())
}

pub fn name_from_url(url: &str) -> Result<String, OpError> {
    let last = url
        .trim_end_matches('/')
        .rsplit(['/', ':'])
        .next()
        .unwrap_or("");

    folder_name(last.strip_suffix(".git").unwrap_or(last))
}

#[cfg(test)]
mod tests {
    use super::{clone_url, folder_name, name_from_url};

    #[test]
    fn folder_names_follow_the_contract() {
        assert!(folder_name("markhor-site").is_ok());
        assert!(folder_name("a.b_c-1").is_ok());

        for bad in ["", ".hidden", "-x", "a/b", "..", &"a".repeat(65), "naïve"] {
            assert!(folder_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn clone_urls_are_limited_to_safe_forms() {
        for good in [
            "https://github.com/zain/site.git",
            "ssh://git@github.com/zain/site",
            "git@github.com:zain/site.git",
        ] {
            assert!(clone_url(good).is_ok(), "{good}");
        }

        for bad in [
            "file:///etc",
            "-uhttps://x/y",
            "/tmp/repo",
            "ext::sh -c touch",
            "https://host",
            "git@host:-oProxyCommand=x",
            "http://github.com/a/b",
        ] {
            assert!(clone_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn github_shorthand_becomes_the_full_url() {
        assert_eq!(
            clone_url("zain/site.git").unwrap(),
            "https://github.com/zain/site.git"
        );
        assert_eq!(
            clone_url("Z_1.a/my-repo").unwrap(),
            "https://github.com/Z_1.a/my-repo"
        );
        assert_eq!(
            clone_url("git@github.com:zain/site.git").unwrap(),
            "git@github.com:zain/site.git"
        );

        for bad in [
            "-x/y", "x/-y", ".x/y", "a/b/c", "../x", "a/", "/b", "a/b c", "a\\b/c",
        ] {
            let refused = clone_url(bad);

            assert!(
                refused
                    .as_ref()
                    .is_err_and(|error| error.to_string().contains("owner/repo")),
                "{bad}: {refused:?}"
            );
        }
    }

    #[test]
    fn clone_names_come_from_the_last_segment() {
        assert_eq!(
            name_from_url("git@github.com:zain/site.git").unwrap(),
            "site"
        );
        assert_eq!(
            name_from_url("https://github.com/zain/site/").unwrap(),
            "site"
        );
    }
}
