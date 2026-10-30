use std::collections::HashMap;

use markhor_contract::git::{DIFF_FILE_CAP, DiffFile};

use crate::git::diff_parse::{Changed, PatchBudget};
use crate::git::diff_stream::Section;

/* a listed change with its counts; None counts mean binary */
pub type Counted = (Changed, Option<(u32, u32)>);

/* patches belong to files by path, never by list position */
pub fn tracked_files(
    changes: Vec<Counted>,
    sections: Vec<Section>,
    budget: &mut PatchBudget,
) -> Vec<DiffFile> {
    let mut by_path: HashMap<String, Section> = sections
        .into_iter()
        .map(|section| (section.path.clone(), section))
        .collect();

    changes
        .into_iter()
        .take(DIFF_FILE_CAP)
        .map(|(change, counts)| {
            let section = by_path.remove(&change.path);
            let binary = counts.is_none() || section.as_ref().is_some_and(|found| found.binary);
            let patch = match section {
                Some(found) => budget.settle(found.text, found.bytes, binary),
                None => budget.settle(None, 0, binary),
            };
            let counts = if binary { None } else { counts };

            DiffFile {
                path: change.path,
                old_path: change.old_path,
                status: change.status,
                additions: counts.map(|(added, _)| added),
                deletions: counts.map(|(_, deleted)| deleted),
                patch,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use markhor_contract::git::{DiffFileStatus, DiffPatch};

    use super::*;

    fn change(path: &str) -> Counted {
        let changed = Changed {
            status: DiffFileStatus::Modified,
            path: path.to_owned(),
            old_path: None,
        };

        (changed, Some((1, 1)))
    }

    fn section(path: &str, text: &str) -> Section {
        Section {
            path: path.to_owned(),
            text: Some(text.to_owned()),
            bytes: text.len() as u64,
            binary: false,
        }
    }

    #[test]
    fn patches_follow_their_path_when_the_lists_differ_in_length() {
        let changes = vec![change("a"), change("b")];
        let sections = vec![section("a", "@@ a\n"), section("b", "@@ b\n")];
        let files = tracked_files(
            changes,
            sections.into_iter().rev().collect(),
            &mut Default::default(),
        );

        assert_eq!(
            files[0].patch,
            DiffPatch::Text {
                text: "@@ a\n".into()
            }
        );
        assert_eq!(
            files[1].patch,
            DiffPatch::Text {
                text: "@@ b\n".into()
            }
        );
    }
}
