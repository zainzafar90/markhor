use markhor_contract::tool_facts::{ToolFacts, ToolKind};

/* a failed or non-edit step changed nothing */
pub fn edit_paths(facts: &ToolFacts, ok: bool) -> Vec<String> {
    if !ok || facts.kind != ToolKind::Edit {
        return Vec::new();
    }

    if facts.paths.is_empty() {
        return facts.target.iter().cloned().collect();
    }

    facts.paths.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(kind: ToolKind, target: Option<&str>, paths: &[&str]) -> ToolFacts {
        ToolFacts {
            kind,
            target: target.map(str::to_owned),
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
            ..ToolFacts::default()
        }
    }

    #[test]
    fn one_file_reads_from_the_target() {
        assert_eq!(
            edit_paths(&facts(ToolKind::Edit, Some("/w/a.rs"), &[]), true),
            ["/w/a.rs"]
        );
    }

    #[test]
    fn several_files_read_from_the_paths() {
        let several = facts(ToolKind::Edit, Some("/w/a.rs"), &["/w/a.rs", "/w/b.rs"]);

        assert_eq!(edit_paths(&several, true), ["/w/a.rs", "/w/b.rs"]);
    }

    #[test]
    fn a_failed_or_other_step_changed_nothing() {
        assert!(edit_paths(&facts(ToolKind::Edit, Some("/w/a.rs"), &[]), false).is_empty());
        assert!(edit_paths(&facts(ToolKind::Read, Some("/w/a.rs"), &[]), true).is_empty());
    }
}
