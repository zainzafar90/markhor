use markhor_contract::project::ReferenceDir;
use serde_json::{Value, json};

use crate::reference::reference_rules;

/* OpenCode 2.0.32: '*' spans '/', last match wins */
fn wildcard(value: &[char], pattern: &[char]) -> bool {
    match pattern.split_first() {
        None => value.is_empty(),
        Some(('*', rest)) => (0..=value.len()).any(|skip| wildcard(&value[skip..], rest)),
        Some((head, rest)) => value
            .split_first()
            .is_some_and(|(first, tail)| (*head == '?' || head == first) && wildcard(tail, rest)),
    }
}

fn matches(value: &str, pattern: &str) -> bool {
    let value: Vec<char> = value.chars().collect();
    let pattern: Vec<char> = pattern.chars().collect();

    wildcard(&value, &pattern)
}

fn effect(rules: &[Value], action: &str, resource: &str) -> String {
    rules
        .iter()
        .rev()
        .find(|rule| {
            matches(action, rule["action"].as_str().unwrap())
                && matches(resource, rule["resource"].as_str().unwrap())
        })
        .map_or("ask".to_owned(), |rule| {
            rule["effect"].as_str().unwrap().to_owned()
        })
}

#[test]
fn edits_inside_references_are_denied_over_a_permissive_agent() {
    let root = tempfile::TempDir::new().unwrap();
    let real = root.path().canonicalize().unwrap();
    let work = real.join("work");

    std::fs::create_dir_all(work.join("refs/cards")).unwrap();
    std::os::unix::fs::symlink(work.join("refs"), real.join("link")).unwrap();

    let reference = ReferenceDir {
        path: format!("{}/", real.join("link").display()),
        hint: None,
    };

    let mut rules = vec![
        json!({"action": "edit", "resource": "*", "effect": "allow"}),
        json!({"action": "external_directory", "resource": "*", "effect": "ask"}),
    ];

    rules.extend(reference_rules(&work.display().to_string(), &[reference]).unwrap());

    let (link, refs) = (real.join("link"), work.join("refs"));
    let (link, refs) = (link.display(), refs.display());

    for denied in [
        format!("{link}/cards/a.ts"),
        format!("{refs}/a.ts"),
        "refs/cards/a.ts".to_owned(),
        "refs".to_owned(),
    ] {
        assert_eq!(effect(&rules, "edit", &denied), "deny", "{denied}");
    }

    for allowed in ["src/a.ts".to_owned(), format!("{refs}-other/a.ts")] {
        assert_eq!(effect(&rules, "edit", &allowed), "allow", "{allowed}");
    }

    assert_eq!(
        effect(&rules, "external_directory", &format!("{link}/cards/*")),
        "allow"
    );
    assert_eq!(effect(&rules, "external_directory", "/elsewhere/*"), "ask");
}

#[test]
fn edits_through_a_project_symlink_into_a_reference_are_denied() {
    let root = tempfile::TempDir::new().unwrap();
    let real = root.path().canonicalize().unwrap();
    let work = real.join("work");

    std::fs::create_dir_all(work.join("sub")).unwrap();
    std::fs::create_dir_all(real.join("refs")).unwrap();
    std::os::unix::fs::symlink(real.join("refs"), work.join("sub/shortcut")).unwrap();

    let reference = ReferenceDir {
        path: real.join("refs").display().to_string(),
        hint: None,
    };

    let mut rules = vec![json!({"action": "edit", "resource": "*", "effect": "allow"})];

    rules.extend(reference_rules(&work.display().to_string(), &[reference]).unwrap());

    let absolute = work.join("sub/shortcut/a.ts");

    for denied in [
        "sub/shortcut/a.ts".to_owned(),
        "sub/shortcut".to_owned(),
        absolute.display().to_string(),
    ] {
        assert_eq!(effect(&rules, "edit", &denied), "deny", "{denied}");
    }

    assert_eq!(effect(&rules, "edit", "sub/other.ts"), "allow");
}
