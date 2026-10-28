use zenro_contract::ids::ConversationId;

use crate::op_error::OpError;

pub const DEFAULT_PREFIX: &str = "zenro/";
const MAX_SLUG: usize = 40;

/* git's ref-name rules, minus the exotic ones */
pub fn ref_ok(name: &str) -> bool {
    let banned = |c: char| c.is_control() || " ~^:?*[\\".contains(c);

    !name.is_empty()
        && !name.starts_with(['/', '-', '.'])
        && !name.ends_with(['/', '.'])
        && !name.ends_with(".lock")
        && !name.contains("..")
        && !name.contains("//")
        && !name.contains("@{")
        && name != "@"
        && !name.chars().any(banned)
        && name
            .split('/')
            .all(|part| !part.starts_with('.') && !part.ends_with(".lock"))
}

pub fn require_ref(name: &str) -> Result<(), OpError> {
    match ref_ok(name) {
        true => Ok(()),
        false => Err(OpError::invalid(format!(
            "{name:.60} is not a valid branch name"
        ))),
    }
}

/* lowercase words joined by dashes; None when nothing is left */
pub fn slug(title: &str) -> Option<String> {
    let mut out = String::new();

    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }

    let cut: String = out.chars().take(MAX_SLUG).collect();
    let trimmed = cut.trim_matches('-');

    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

pub fn short_id(conversation_id: ConversationId) -> String {
    let hex = conversation_id.0.simple().to_string();

    hex[hex.len() - 12..].to_owned()
}

/* the first choice; callers add -2, -3 on a collision */
pub fn branch_name(prefix: &str, title: Option<&str>, conversation_id: ConversationId) -> String {
    let tail = title
        .and_then(slug)
        .unwrap_or_else(|| short_id(conversation_id));

    format!("{prefix}{tail}")
}

pub fn with_suffix(name: &str, attempt: u32) -> String {
    match attempt {
        0 | 1 => name.to_owned(),
        n => format!("{name}-{n}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_follow_git_ref_rules() {
        assert!(ref_ok("zenro/fix-login"));
        assert!(!ref_ok("a..b"));
        assert!(!ref_ok("has space"));
        assert!(!ref_ok("x.lock"));
        assert!(!ref_ok("-rf"));
        assert!(!ref_ok("end/"));
    }

    #[test]
    fn slugs_are_clean_and_capped() {
        assert_eq!(slug("Fix the Login!!").as_deref(), Some("fix-the-login"));
        assert_eq!(slug("  ...  "), None);
        assert!(slug(&"a".repeat(100)).is_some_and(|s| s.len() == MAX_SLUG));
    }

    #[test]
    fn collisions_get_a_numbered_suffix() {
        assert_eq!(with_suffix("zenro/x", 1), "zenro/x");
        assert_eq!(with_suffix("zenro/x", 2), "zenro/x-2");
    }
}
