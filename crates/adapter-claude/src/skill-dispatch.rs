/* ported from T3 Code (MIT): apps/server/src/provider/Drivers/ClaudeSkillDispatch.ts */
use std::path::{Path, PathBuf};

/* Claude expands a skill only when /name starts a text block */
#[derive(Debug, PartialEq, Eq)]
pub struct SkillSplit {
    pub leading: String,
    pub command: String,
}

/* None: nothing to move; a prompt opening with a slash stays whole */
pub fn find_skill_split(prompt: &str, is_skill: impl Fn(&str) -> bool) -> Option<SkillSplit> {
    if prompt.trim_start().starts_with('/') {
        return None;
    }

    let (start, end, name) = mentions(prompt)
        .into_iter()
        .rev()
        .find(|(_, _, name)| is_skill(name))?;
    let leading = prompt[..start].trim();

    if leading.is_empty() {
        return None;
    }

    Some(SkillSplit {
        leading: leading.to_owned(),
        command: format!("/{name}{}", &prompt[end..]).trim_end().to_owned(),
    })
}

/* (start, end, name) of each /name token between whitespace */
fn mentions(prompt: &str) -> Vec<(usize, usize, &str)> {
    let mut found = Vec::new();
    let mut offset = 0;

    for piece in prompt.split_inclusive(char::is_whitespace) {
        let token = piece.trim_end();

        if let Some(name) = token.strip_prefix('/').filter(|name| skill_name(name)) {
            found.push((offset, offset + token.len(), name));
        }

        offset += piece.len();
    }

    found
}

fn skill_name(name: &str) -> bool {
    let plain = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '_' | '-'));

    plain
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.chars().any(|c| c.is_ascii_alphabetic())
        && !number_like(name)
}

/* "5k", "2e10": amounts, not names */
fn number_like(name: &str) -> bool {
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit() || c == '_');

    matches!(rest, "" | "k" | "K" | "m" | "M" | "b" | "B" | "t" | "T")
        || rest
            .strip_prefix(['e', 'E'])
            .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

/* where Claude keeps skills for this turn */
pub fn skill_roots(cwd: &str, config_root: Option<&Path>) -> Vec<PathBuf> {
    [
        Some(Path::new(cwd).join(".claude").join("skills")),
        config_root.map(|root| root.join("skills")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/* a plugin skill (name with a colon) is not looked up */
pub fn skill_on_disk(roots: &[PathBuf], name: &str) -> bool {
    skill_name(name)
        && !name.contains(':')
        && roots
            .iter()
            .any(|root| root.join(name).join("SKILL.md").is_file())
}
