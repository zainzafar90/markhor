use std::path::Path;

use crate::reference::{ReferenceGuard, denial};

/* the guard extension writes into nothing else */
pub const ALLOW: &str = "allow";

/* mirrors pi's resolveToCwd spelling rules */
pub fn pi_spelling(raw: &str, home: Option<&Path>) -> String {
    let spaced: String = raw
        .chars()
        .map(|c| if unicode_space(c) { ' ' } else { c })
        .collect();
    let bare = spaced.strip_prefix('@').unwrap_or(&spaced);

    if let Some(home) = home {
        if bare == "~" {
            return home.display().to_string();
        }

        if let Some(rest) = bare.strip_prefix("~/") {
            return home.join(rest).display().to_string();
        }
    }

    bare.strip_prefix("file://").unwrap_or(bare).to_owned()
}

/* ALLOW, or the denial pi shows the model */
pub fn verdict(guard: &ReferenceGuard, raw: &str, home: Option<&Path>) -> String {
    let target = pi_spelling(raw, home);

    match guard.guarded_root(&target) {
        Some(root) => denial(raw, root),
        None => ALLOW.to_owned(),
    }
}

fn unicode_space(c: char) -> bool {
    matches!(
        c,
        '\u{00A0}' | '\u{2000}'..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use zenro_contract::project::ReferenceDir;

    #[test]
    fn spellings_expand_like_pi() {
        let home = Path::new("/home/z");

        assert_eq!(pi_spelling("@src/a.rs", Some(home)), "src/a.rs");
        assert_eq!(pi_spelling("~", Some(home)), "/home/z");
        assert_eq!(pi_spelling("@~/refs/a", Some(home)), "/home/z/refs/a");
        assert_eq!(pi_spelling("file:///r/a", Some(home)), "/r/a");
        assert_eq!(pi_spelling("a\u{00A0}b", None), "a b");
        assert_eq!(pi_spelling("~/x", None), "~/x");
    }

    #[test]
    fn writes_into_a_reference_are_denied_by_any_spelling() {
        let root = tempfile::TempDir::new().unwrap();
        let work = root.path().join("work");
        let refs = root.path().join("refs");

        std::fs::create_dir_all(&work).unwrap();
        std::fs::create_dir_all(&refs).unwrap();

        let reference = ReferenceDir {
            path: refs.display().to_string(),
            hint: None,
        };
        let guard = ReferenceGuard::new(&work.display().to_string(), &[reference]).unwrap();

        assert_eq!(verdict(&guard, "src/a.rs", None), ALLOW);
        assert!(verdict(&guard, "@../refs/a.rs", None).starts_with("Denied in Zenro"));
        assert!(verdict(&guard, "~/refs/b.rs", Some(root.path())).starts_with("Denied"));
    }
}
