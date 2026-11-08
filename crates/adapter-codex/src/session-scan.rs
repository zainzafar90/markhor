/* ported from T3 Code (MIT): apps/server/src/project/AgentSessionScanner.ts */
use std::io;
use std::path::Path;

use markhor_contract::session_lines::{HEAD_BYTES, head_bytes};
use markhor_contract::session_scan::{FolderScan, fold_sessions};

use crate::session_list::read_meta;
use crate::session_walk::{rollouts, stat_all};

/* 32 KB prefix per rollout; skip subagents */
pub fn scan_folders(root: &Path) -> io::Result<FolderScan> {
    let (paths, truncated) = rollouts(root)?;
    let seen = stat_all(paths).into_iter().filter_map(|rollout| {
        let (bytes, complete) = head_bytes(&rollout.path, HEAD_BYTES)
            .inspect_err(|error| tracing::debug!(%error, "codex rollout head unreadable"))
            .ok()?;
        let meta = read_meta(&bytes, complete)?;

        if meta.subagent {
            return None;
        }

        Some((meta.cwd?, rollout.modified_ms))
    });

    Ok(fold_sessions(seen, truncated))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::session_test_home::{CURRENT, IDS, home, write_rollout};

    #[test]
    fn folders_group_by_the_rollouts_recorded_cwd() {
        let home = home();
        let other = home.project.parent().unwrap().join("site");

        write_rollout(&home, &home.project, IDS[0], CURRENT, 100);
        write_rollout(&home, &home.project, IDS[1], CURRENT, 10);
        write_rollout(&home, &other, IDS[2], CURRENT, 50);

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
    fn no_sessions_folder_is_an_empty_scan() {
        let home = home();

        assert_eq!(scan_folders(&home.root).unwrap(), FolderScan::default());
    }
}
