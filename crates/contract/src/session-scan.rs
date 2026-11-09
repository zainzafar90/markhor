/* ported from T3 Code (MIT): apps/server/src/project/AgentSessionScanner.ts */
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::harness::Harness;
use crate::ids::{EnvironmentId, ProjectId};

/* one folder an agent recorded sessions in */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionFolder {
    pub path: String,
    pub sessions: u64,
    pub last_active_ms: u64,
}

/* truncated: the per-source file cap was reached */
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderScan {
    pub folders: Vec<SessionFolder>,
    pub truncated: bool,
}

/* one folder across agents */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportCandidate {
    pub path: String,
    pub title: String,
    pub harnesses: Vec<Harness>,
    pub sessions: u64,
    pub last_active_ms: u64,
    pub project_id: Option<ProjectId>,
    /* labels of the accounts whose folders hold sessions */
    #[serde(default)]
    pub accounts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportCandidates {
    pub environment_id: EnvironmentId,
    /* the machine whose files were scanned */
    pub host: String,
    pub candidates: Vec<ImportCandidate>,
    pub truncated: bool,
}

/* absolute recorded folders only; newest folder first */
pub fn fold_sessions(
    sessions: impl IntoIterator<Item = (String, u64)>,
    truncated: bool,
) -> FolderScan {
    let mut by_path: BTreeMap<String, SessionFolder> = BTreeMap::new();

    for (path, modified_ms) in sessions {
        if !path.starts_with('/') {
            continue;
        }

        let folder = by_path.entry(path.clone()).or_insert(SessionFolder {
            path,
            sessions: 0,
            last_active_ms: 0,
        });

        folder.sessions += 1;
        folder.last_active_ms = folder.last_active_ms.max(modified_ms);
    }

    let mut folders: Vec<SessionFolder> = by_path.into_values().collect();

    folders.sort_by(|a, b| (b.last_active_ms, &a.path).cmp(&(a.last_active_ms, &b.path)));

    FolderScan { folders, truncated }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_fold_into_one_row_per_folder_newest_first() {
        let scan = fold_sessions(
            [
                ("/w/a".to_owned(), 10),
                ("/w/b".to_owned(), 30),
                ("/w/a".to_owned(), 20),
                ("relative".to_owned(), 99),
            ],
            true,
        );

        assert!(scan.truncated);
        assert_eq!(
            scan.folders,
            [
                SessionFolder {
                    path: "/w/b".to_owned(),
                    sessions: 1,
                    last_active_ms: 30
                },
                SessionFolder {
                    path: "/w/a".to_owned(),
                    sessions: 2,
                    last_active_ms: 20
                },
            ]
        );
    }
}
