use markhor_contract::ids::ProjectId;
use markhor_contract::project::{CloneProject, CreateProject};

use crate::ffi::ffi_error::CoreError;

const MAX_FOLDER_NAME: usize = 64;
const MAX_URL: usize = 2048;
const MAX_PATH: usize = 4096;

/* mirrors the server rules */
pub fn folder_name(text: &str) -> Result<String, CoreError> {
    let text = text.trim();

    if text.is_empty() {
        return Err(CoreError::invalid("give the folder a name"));
    }

    let mut chars = text.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_alphanumeric());
    let rest_ok = chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));

    if !first_ok || !rest_ok || text.len() > MAX_FOLDER_NAME {
        return Err(CoreError::invalid(
            "use up to 64 letters, numbers, dots, dashes or underscores, starting with a letter or number",
        ));
    }

    Ok(text.to_owned())
}

fn plain(part: &str) -> bool {
    !part.is_empty()
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn scp_form(text: &str) -> bool {
    let Some((user_host, path)) = text.split_once(':') else {
        return false;
    };
    let Some((user, host)) = user_host.split_once('@') else {
        return false;
    };

    plain(user) && plain(host) && !path.is_empty() && !path.starts_with('-')
}

/* github shorthand: owner/repo */
fn owner_repo_form(text: &str) -> bool {
    let Some((owner, repo)) = text.split_once('/') else {
        return false;
    };
    let named = |part: &str| plain(part) && !matches!(part, "." | "..");

    named(owner) && named(repo)
}

fn url_form(text: &str) -> bool {
    match text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("ssh://"))
    {
        Some(rest) => matches!(
            rest.split_once('/'),
            Some((host, path)) if !host.is_empty() && !path.is_empty()
        ),
        None => scp_form(text) || owner_repo_form(text),
    }
}

pub fn clone_url(text: &str) -> Result<String, CoreError> {
    let text = text.trim();
    let unsafe_text = text.len() > MAX_URL
        || text.starts_with('-')
        || text.chars().any(|c| c.is_whitespace() || c.is_control());

    if text.is_empty() || unsafe_text || !url_form(text) {
        return Err(CoreError::invalid(
            "use owner/repo, or an https://, ssh:// or user@host:path address",
        ));
    }

    Ok(text.to_owned())
}

/* empty: projects root; server checks home */
pub fn parent_path(text: &str) -> Result<Option<String>, CoreError> {
    let text = text.trim();

    if text.is_empty() {
        return Ok(None);
    }

    if !text.starts_with('/') || text.len() > MAX_PATH || text.chars().any(char::is_control) {
        return Err(CoreError::invalid("use a full folder path starting with /"));
    }

    Ok(Some(text.to_owned()))
}

/* last address segment without .git */
pub fn name_from_url(url: &str) -> Result<String, CoreError> {
    let last = url
        .trim_end_matches('/')
        .rsplit(['/', ':'])
        .next()
        .unwrap_or("");

    folder_name(last.strip_suffix(".git").unwrap_or(last))
}

pub fn create_body(id: ProjectId, name: &str) -> Result<CreateProject, CoreError> {
    Ok(CreateProject {
        project_id: id,
        name: folder_name(name)?,
        default_harness: None,
    })
}

pub fn clone_body(
    id: ProjectId,
    url: &str,
    name: &str,
    parent: &str,
) -> Result<CloneProject, CoreError> {
    let url = clone_url(url)?;
    let name = match name.trim() {
        "" => name_from_url(&url)?,
        given => folder_name(given)?,
    };

    Ok(CloneProject {
        project_id: id,
        url,
        name: Some(name),
        default_harness: None,
        parent_path: parent_path(parent)?,
    })
}
