use std::path::{Component, Path, PathBuf};

use markhor_contract::adapter::AdapterError;
use markhor_contract::project::ReferenceDir;
use serde_json::{Value, json};

use crate::reference_links::link_denials;

/* OpenCode matches resources lexically; send both spellings */
pub fn reference_rules(cwd: &str, references: &[ReferenceDir]) -> Result<Vec<Value>, AdapterError> {
    let cwds = spellings(Path::new(cwd));
    let mut rules = Vec::new();

    for reference in references {
        for root in reference_spellings(&reference.path)? {
            rules.push(rule("external_directory", &format!("{root}/*"), "allow"));
            rules.extend(edit_denials(&root));

            for cwd in &cwds {
                let inside = Path::new(&root).strip_prefix(cwd).ok();

                if let Some(relative) = inside.and_then(Path::to_str).filter(|rel| !rel.is_empty())
                {
                    rules.extend(edit_denials(relative));
                }
            }
        }
    }

    rules.extend(link_denials(&cwds, references));
    rules.dedup();

    Ok(rules)
}

/* ours go last: OpenCode's last match wins */
pub fn with_rules(existing: &[Value], ours: &[Value], retired: &[Value]) -> Option<Vec<Value>> {
    let stale = existing.iter().any(|rule| retired.contains(rule));

    if !stale && (ours.is_empty() || existing.ends_with(ours)) {
        return None;
    }

    let mut merged: Vec<Value> = existing
        .iter()
        .filter(|rule| !ours.contains(rule) && !retired.contains(rule))
        .cloned()
        .collect();

    merged.extend_from_slice(ours);

    Some(merged)
}

pub fn rule(action: &str, resource: &str, effect: &str) -> Value {
    json!({ "action": action, "resource": resource, "effect": effect })
}

pub fn edit_denials(root: &str) -> [Value; 2] {
    [
        rule("edit", root, "deny"),
        rule("edit", &format!("{root}/*"), "deny"),
    ]
}

fn reference_spellings(path: &str) -> Result<Vec<String>, AdapterError> {
    let invalid = || {
        AdapterError::InvalidRequest(format!(
            "reference folder is not an existing absolute directory: {path}"
        ))
    };

    let path = Path::new(path);

    if !path.is_absolute() || !path.is_dir() {
        return Err(invalid());
    }

    spellings(path)
        .iter()
        .map(|spelling| spelling.to_str().map(str::to_owned).ok_or_else(invalid))
        .collect()
}

fn spellings(path: &Path) -> Vec<PathBuf> {
    let lexical = lexical(path);
    let mut all = vec![lexical.clone()];

    if let Ok(real) = path.canonicalize()
        && real != lexical
    {
        all.push(real);
    }

    all
}

fn lexical(path: &Path) -> PathBuf {
    path.components()
        .fold(PathBuf::new(), |mut out, component| {
            match component {
                Component::ParentDir => {
                    out.pop();
                }
                Component::CurDir => {}
                other => out.push(other),
            }

            out
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(path: String) -> ReferenceDir {
        ReferenceDir { path, hint: None }
    }

    fn resources(rules: &[Value], action: &str) -> Vec<String> {
        rules
            .iter()
            .filter(|rule| rule["action"] == action)
            .map(|rule| format!("{} {}", rule["resource"].as_str().unwrap(), rule["effect"]))
            .collect()
    }

    #[test]
    fn slashes_dots_and_symlinks_become_every_spelling() {
        let root = tempfile::TempDir::new().unwrap();
        let real = root.path().canonicalize().unwrap();
        let work = real.join("work");

        std::fs::create_dir_all(work.join("refs")).unwrap();
        std::os::unix::fs::symlink(work.join("refs"), real.join("link")).unwrap();

        let given = format!("{}/work/../link/", real.display());
        let rules = reference_rules(&work.display().to_string(), &[reference(given)]).unwrap();
        let (link, refs) = (real.join("link"), work.join("refs"));
        let (link, refs) = (link.display(), refs.display());

        assert_eq!(
            resources(&rules, "external_directory"),
            [format!("{link}/* \"allow\""), format!("{refs}/* \"allow\"")]
        );
        assert_eq!(
            resources(&rules, "edit"),
            [
                format!("{link} \"deny\""),
                format!("{link}/* \"deny\""),
                format!("{refs} \"deny\""),
                format!("{refs}/* \"deny\""),
                "refs \"deny\"".to_owned(),
                "refs/* \"deny\"".to_owned(),
            ]
        );
    }

    #[test]
    fn missing_or_relative_references_are_rejected() {
        for bad in [
            "relative/dir".to_owned(),
            "/nonexistent/markhor-ref".to_owned(),
        ] {
            let result = reference_rules("/", &[reference(bad)]);

            assert!(matches!(result, Err(AdapterError::InvalidRequest(_))));
        }

        assert!(reference_rules("/", &[]).unwrap().is_empty());
    }

    #[test]
    fn our_rules_move_last_once() {
        let user = rule("bash", "*", "ask");
        let ours = vec![rule("edit", "/r/*", "deny")];

        assert_eq!(with_rules(&[], &[], &[]), None);
        assert_eq!(
            with_rules(&[ours[0].clone(), user.clone()], &ours, &[]),
            Some(vec![user.clone(), ours[0].clone()])
        );
        assert_eq!(with_rules(&[user, ours[0].clone()], &ours, &[]), None);
    }
}
