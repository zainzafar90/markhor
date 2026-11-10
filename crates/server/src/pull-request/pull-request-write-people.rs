use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_detail::PrHeader;
use serde_json::json;

use crate::op_error::OpError;
use crate::pull_request::gh::GH_DEADLINE;
use crate::pull_request::write_host::require_state;
use crate::pull_request::write_run::gh_write;
use crate::pull_request::write_send::Target;
use crate::pull_request::write_stop::WriteStop;

pub const LABEL_CAP: usize = 50;
pub const NAMES_CAP: usize = 20;
const LOGIN_CAP: usize = 39;
const TEAM_SLUG_CAP: usize = 100;

/* host limit; gh splits commas */
fn label_ok(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= LABEL_CAP
        && !name.contains(',')
        && !name.chars().any(char::is_control)
}

/* letters, digits and single inner hyphens */
pub fn login_ok(login: &str) -> bool {
    !login.is_empty()
        && login.len() <= LOGIN_CAP
        && !login.starts_with('-')
        && !login.ends_with('-')
        && !login.contains("--")
        && login
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn check_list(what: &str, names: &[String], ok: fn(&str) -> bool) -> Result<(), OpError> {
    if names.len() > NAMES_CAP {
        return Err(OpError::invalid(format!(
            "at most {NAMES_CAP} {what} change at once"
        )));
    }

    if names.iter().any(|name| !ok(name)) {
        return Err(OpError::invalid(format!("a {what} name is not valid")));
    }

    Ok(())
}

pub fn check_labels(add: &[String], remove: &[String]) -> Result<(), OpError> {
    if add.is_empty() && remove.is_empty() {
        return Err(OpError::invalid("name a label to add or remove"));
    }

    check_list("label", add, label_ok)?;
    check_list("label", remove, label_ok)?;

    if add.iter().any(|name| remove.contains(name)) {
        return Err(OpError::invalid(
            "a label cannot be added and removed at once",
        ));
    }

    Ok(())
}

/* lowercase letters, digits, - _ . */
pub fn team_slug_ok(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= TEAM_SLUG_CAP
        && slug
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.'))
}

pub fn check_reviewers(logins: &[String], team_slugs: &[String]) -> Result<(), OpError> {
    if logins.is_empty() && team_slugs.is_empty() {
        return Err(OpError::invalid("name a reviewer"));
    }

    check_list("reviewer", logins, login_ok)?;
    check_list("team", team_slugs, team_slug_ok)
}

pub fn reviewers_body(logins: &[String], team_slugs: &[String]) -> String {
    if team_slugs.is_empty() {
        return json!({ "reviewers": logins }).to_string();
    }

    json!({ "reviewers": logins, "team_reviewers": team_slugs }).to_string()
}

pub fn next_labels(live: &[String], add: &[String], remove: &[String]) -> Vec<String> {
    let mut next: Vec<String> = live
        .iter()
        .filter(|name| !remove.contains(name))
        .cloned()
        .collect();

    for name in add {
        if !next.contains(name) {
            next.push(name.clone());
        }
    }

    next
}

/* replaces the set; header read just before */
pub async fn set_labels(
    target: &Target<'_>,
    header: &PrHeader,
    add: &[String],
    remove: &[String],
) -> Result<(), WriteStop> {
    let next = next_labels(&header.labels, add, remove);
    let path = format!(
        "repos/{}/issues/{}/labels",
        target.scope.repo, target.number
    );
    let args = ["api", path.as_str(), "--method", "PUT", "--input", "-"];
    let body = json!({ "labels": next }).to_string();

    Ok(gh_write(
        target.scope.dir,
        &args,
        Some(body.into_bytes()),
        GH_DEADLINE,
    )
    .await?)
}

pub async fn request_reviewers(
    target: &Target<'_>,
    header: &PrHeader,
    (logins, team_slugs): (&[String], &[String]),
    on: bool,
) -> Result<(), WriteStop> {
    let rule = "reviewers change on an open pull request only";

    require_state(header, &[PrState::Open, PrState::Draft], rule)?;

    if on
        && logins
            .iter()
            .any(|login| login.eq_ignore_ascii_case(&header.author))
    {
        return Err(OpError::invalid("the author cannot review their own pull request").into());
    }

    let path = format!(
        "repos/{}/pulls/{}/requested_reviewers",
        target.scope.repo, target.number
    );
    let method = if on { "POST" } else { "DELETE" };
    let args = ["api", path.as_str(), "--method", method, "--input", "-"];
    let body = reviewers_body(logins, team_slugs);

    Ok(gh_write(
        target.scope.dir,
        &args,
        Some(body.into_bytes()),
        GH_DEADLINE,
    )
    .await?)
}

#[cfg(test)]
#[path = "pull-request-write-people-tests.rs"]
mod tests;
