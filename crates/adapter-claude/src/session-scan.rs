/* ported from T3 Code (MIT): apps/server/src/project/AgentSessionScanner.ts */
use std::io;
use std::path::Path;

use markhor_contract::session_lines::{HEAD_BYTES, head_lines};
use markhor_contract::session_scan::{FolderScan, fold_sessions};
use markhor_contract::session_store::SOURCE_FILE_CAP;

use crate::session_dirs::{ENTRY_BUDGET, Gather, collect_dir};
use crate::session_record::parse_record;

/* 32 KB prefix read per file */
pub fn scan_folders(root: &Path) -> io::Result<FolderScan> {
    let projects = match std::fs::read_dir(root.join("projects")) {
        Ok(projects) => projects,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(FolderScan::default()),
        Err(error) => return Err(error),
    };
    let mut gather = Gather {
        found: Vec::new(),
        entries_left: ENTRY_BUDGET,
        keep: SOURCE_FILE_CAP,
        cut: false,
    };

    for project in projects.flatten() {
        if project.path().is_dir() {
            collect_dir(&project.path(), &mut gather)?;
        }
    }

    gather.newest_first();

    let truncated = gather.cut || gather.found.len() > SOURCE_FILE_CAP;

    gather.found.truncate(SOURCE_FILE_CAP);

    let seen = gather.found.iter().filter_map(|candidate| {
        let lines = head_lines(&candidate.path, HEAD_BYTES)
            .inspect_err(|error| tracing::debug!(%error, "claude session head unreadable"))
            .ok()?;
        let cwd = lines
            .iter()
            .filter_map(|line| parse_record(line))
            .find_map(|record| record.cwd)?;

        Some((cwd, candidate.modified_ms))
    });

    Ok(fold_sessions(seen, truncated))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::session_test_home::{FIXTURE, IDS, home, write_session};

    #[test]
    fn folders_group_by_recorded_cwd_across_project_dirs() {
        let home = home();
        let other = home.project.parent().unwrap().join("site");

        std::fs::create_dir_all(&other).unwrap();
        write_session(&home, &home.project, IDS[0], FIXTURE, 100);
        write_session(&home, &home.project, IDS[1], FIXTURE, 10);
        write_session(&home, &other, IDS[2], FIXTURE, 50);
        write_session(&home, &other, "not-a-session", FIXTURE, 1);

        let scan = scan_folders(&home.root).unwrap();
        let rows: Vec<(String, u64)> = scan
            .folders
            .iter()
            .map(|folder| (folder.path.clone(), folder.sessions))
            .collect();

        assert!(!scan.truncated);
        assert_eq!(
            rows,
            [
                (home.project.to_string_lossy().into_owned(), 2),
                (other.to_string_lossy().into_owned(), 1),
            ]
        );
    }

    #[test]
    fn no_projects_folder_is_an_empty_scan() {
        let home = home();

        assert_eq!(scan_folders(&home.root).unwrap(), FolderScan::default());
    }
}
