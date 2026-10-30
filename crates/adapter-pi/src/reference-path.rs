use std::path::Path;

use crate::reference::{ReferenceGuard, denial};
use crate::reference_url::file_url_path;

/* the guard extension writes into nothing else */
pub const ALLOW: &str = "allow";

/* pi's resolveToCwd; None: unresolvable here */
pub fn pi_spelling(raw: &str, home: Option<&Path>) -> Option<String> {
    let spaced: String = raw
        .chars()
        .map(|c| if unicode_space(c) { ' ' } else { c })
        .collect();
    let bare = spaced.strip_prefix('@').unwrap_or(&spaced);

    if bare == "~" {
        return home?.to_str().map(str::to_owned);
    }

    if let Some(rest) = bare.strip_prefix("~/") {
        return Some(node_join(home?.to_str()?, rest));
    }

    match bare.starts_with("file://") {
        true => file_url_path(bare),
        false => Some(bare.to_owned()),
    }
}

/* ALLOW, or the denial pi shows the model */
pub fn verdict(guard: &ReferenceGuard, raw: &str, home: Option<&Path>) -> String {
    let Some(target) = pi_spelling(raw, home) else {
        return format!("Denied in Markhor: {raw} is a path spelling Markhor cannot check");
    };

    match guard.guarded_root(&target) {
        Ok(Some(root)) => denial(raw, root),
        Ok(None) => ALLOW.to_owned(),
        Err(error) => {
            tracing::warn!(%error, "cannot inspect a pi write path; denied");

            format!("Denied in Markhor: {raw} could not be checked ({error})")
        }
    }
}

/* Node's path.join; Path::join drops home on "/" */
fn node_join(home: &str, rest: &str) -> String {
    match (home.is_empty(), rest.is_empty()) {
        (true, true) => ".".to_owned(),
        (true, false) => rest.to_owned(),
        (false, true) => home.to_owned(),
        (false, false) => format!("{home}/{rest}"),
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
    use markhor_contract::project::ReferenceDir;

    #[test]
    fn spellings_expand_like_pi() {
        let home = Path::new("/home/z");

        let spelled = |raw: &str, home: Option<&Path>| pi_spelling(raw, home).unwrap();

        assert_eq!(spelled("@src/a.rs", Some(home)), "src/a.rs");
        assert_eq!(spelled("~", Some(home)), "/home/z");
        assert_eq!(spelled("@~/refs/a", Some(home)), "/home/z/refs/a");
        assert_eq!(spelled("file:///r/a", Some(home)), "/r/a");
        assert_eq!(spelled("a\u{00A0}b", None), "a b");
        assert_eq!(pi_spelling("~/x", None), None);
        assert_eq!(pi_spelling("~", None), None);
        assert_eq!(pi_spelling("file://host/r", None), None);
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
        assert!(verdict(&guard, "@../refs/a.rs", None).starts_with("Denied in Markhor"));
        assert!(verdict(&guard, "~/refs/b.rs", Some(root.path())).starts_with("Denied"));
        assert!(verdict(&guard, "~//refs/b.rs", Some(root.path())).starts_with("Denied"));
        assert!(verdict(&guard, "~/x", None).starts_with("Denied"));
    }

    #[test]
    fn file_urls_are_decoded_like_pi_before_the_check() {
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
        let base = root.path().display();

        let tricks = [
            format!("file://{base}/%72efs/a.ts"),
            format!("file://localhost{base}/refs/a.ts"),
            format!("file://LocalHost{base}/refs/a.ts"),
            format!("file://{base}/work/%2e%2E/refs/a.ts"),
            format!("file://{base}/refs/a.ts\t"),
            format!("file://{base}/re\nfs/a.ts"),
            format!("file://other{base}/refs/a.ts"),
            format!("file://{base}/work/a%2frefs"),
            format!("file://{base}/work\\..\\refs\\a.ts"),
            format!("file://{base}/refs%zz"),
            format!("file://{base}/work/a.ts?x"),
            format!("file://{base}/refs//../a.ts"),
            format!("file://{base}/refs//%2e%2e/a.ts"),
            format!("file://{base}/refs//.%2E/a.ts"),
        ];

        for trick in tricks {
            assert!(
                verdict(&guard, &trick, None).starts_with("Denied"),
                "{trick}"
            );
        }

        assert_eq!(
            verdict(&guard, &format!("file://{base}/work/a.ts"), None),
            ALLOW
        );
        assert_eq!(
            verdict(
                &guard,
                &format!("file://localhost{base}/work/a%20b.ts"),
                None
            ),
            ALLOW
        );
    }
}
