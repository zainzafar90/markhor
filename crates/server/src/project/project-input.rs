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

    if let Some(rest) = text.strip_prefix("https://")
        && rest
            .split('/')
            .next()
            .is_some_and(|host| host.contains('@'))
    {
        return Err(OpError::invalid(
            "url must not carry a user or token; use a git credential helper",
        ));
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
#[path = "project-input-tests.rs"]
mod tests;
