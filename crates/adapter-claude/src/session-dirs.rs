use std::io;
use std::path::{Path, PathBuf};

use markhor_contract::session_lines::modified_ms;
use markhor_contract::session_store::{SOURCE_FILE_CAP, is_uuid};

/* long folder names are cut and hashed */
const ENCODED_CAP: usize = 200;

#[derive(Debug, Clone)]
pub struct Candidate {
    pub path: PathBuf,
    pub id: String,
    pub modified_ms: u64,
    pub size_bytes: u64,
}

/* Claude's folder name: every non-alphanumeric becomes "-" */
pub fn encode_folder(folder: &Path) -> String {
    folder
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn dir_matches(name: &str, encoded: &[String]) -> bool {
    encoded.iter().any(|encoded| {
        name == encoded
            || (encoded.len() > ENCODED_CAP && name.starts_with(&encoded[..ENCODED_CAP]))
    })
}

/* entries read per listing; the newest are kept */
pub(crate) const ENTRY_BUDGET: usize = 100_000;

pub(crate) struct Gather {
    pub(crate) found: Vec<Candidate>,
    pub(crate) entries_left: usize,
    pub(crate) keep: usize,
    pub(crate) cut: bool,
}

impl Gather {
    pub(crate) fn newest_first(&mut self) {
        self.found
            .sort_by(|a, b| (b.modified_ms, &b.id).cmp(&(a.modified_ms, &a.id)));
    }

    /* memory stays under twice the kept count */
    fn add(&mut self, candidate: Candidate) {
        self.found.push(candidate);

        if self.found.len() >= self.keep * 2 {
            self.newest_first();
            self.found.truncate(self.keep);
            self.cut = true;
        }
    }
}

/* stat only; newest first */
pub fn candidates(root: &Path, folders: &[PathBuf]) -> io::Result<(Vec<Candidate>, bool)> {
    candidates_within(root, folders, ENTRY_BUDGET, SOURCE_FILE_CAP)
}

fn candidates_within(
    root: &Path,
    folders: &[PathBuf],
    entries: usize,
    keep: usize,
) -> io::Result<(Vec<Candidate>, bool)> {
    let encoded: Vec<String> = folders.iter().map(|folder| encode_folder(folder)).collect();
    let projects = match std::fs::read_dir(root.join("projects")) {
        Ok(projects) => projects,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok((Vec::new(), false)),
        Err(error) => return Err(error),
    };
    let mut gather = Gather {
        found: Vec::new(),
        entries_left: entries,
        keep,
        cut: false,
    };

    for project in projects.flatten() {
        if dir_matches(&project.file_name().to_string_lossy(), &encoded) {
            collect_dir(&project.path(), &mut gather)?;
        }
    }

    gather.newest_first();

    let truncated = gather.cut || gather.found.len() > keep;

    gather.found.truncate(keep);

    Ok((gather.found, truncated))
}

pub(crate) fn collect_dir(dir: &Path, gather: &mut Gather) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)?.flatten() {
        if gather.entries_left == 0 {
            gather.cut = true;

            return Ok(());
        }

        gather.entries_left -= 1;

        let path = entry.path();
        let Some(id) = session_id(&path) else {
            continue;
        };
        let Ok(metadata) = entry.metadata() else {
            continue;
        };

        if metadata.is_file() {
            gather.add(Candidate {
                path,
                id,
                modified_ms: modified_ms(&metadata),
                size_bytes: metadata.len(),
            });
        }
    }

    Ok(())
}

/* sidechain files are not sessions; ids are UUIDs */
fn session_id(path: &Path) -> Option<String> {
    if path.extension()? != "jsonl" {
        return None;
    }

    let stem = path.file_stem()?.to_str()?;

    is_uuid(stem).then(|| stem.to_owned())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::session_test_home::{FIXTURE, IDS, home, write_session};

    fn three_sessions() -> crate::session_test_home::Home {
        let home = home();

        for (at, id) in IDS.iter().enumerate() {
            write_session(&home, &home.project, id, FIXTURE, 10 * (at as u64 + 1));
        }

        home
    }

    #[test]
    fn discovery_keeps_the_newest_and_says_it_dropped_the_rest() {
        let home = three_sessions();
        let (found, truncated) =
            candidates_within(&home.root, std::slice::from_ref(&home.project), 100, 1).unwrap();

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, IDS[0]);
        assert!(truncated);
    }

    #[test]
    fn discovery_stops_reading_entries_at_its_budget() {
        let home = three_sessions();
        let (found, truncated) =
            candidates_within(&home.root, std::slice::from_ref(&home.project), 2, 10).unwrap();

        assert_eq!(found.len(), 2);
        assert!(truncated);
    }

    #[test]
    fn a_folder_inside_the_budget_is_not_marked_truncated() {
        let home = three_sessions();
        let (found, truncated) =
            candidates_within(&home.root, std::slice::from_ref(&home.project), 100, 10).unwrap();

        assert_eq!(found.len(), 3);
        assert!(!truncated);
    }
}
