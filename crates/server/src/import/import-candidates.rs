/* ported from T3 Code (MIT): apps/server/src/project/AgentSessionScanner.ts */
use std::collections::HashMap;
use std::path::Path;

use markhor_contract::harness::Harness;
use markhor_contract::ids::ProjectId;
use markhor_contract::session_scan::{FolderScan, ImportCandidate, ImportCandidates};
use markhor_contract::session_store::{SessionError, SessionStore};

use crate::command::receipt::parse_uuid;
use crate::import::source::{host_name, with_sessions};
use crate::op_error::OpError;
use crate::project::paths::WorkspaceRoots;
use crate::server_app::App;

/* rows returned; the rest are older */
pub const CANDIDATE_CAP: usize = 200;

/* folders gone or outside home cannot become projects */
pub fn merge_candidates(
    scans: Vec<(Harness, FolderScan)>,
    roots: &WorkspaceRoots,
    projects: &HashMap<String, ProjectId>,
) -> (Vec<ImportCandidate>, bool) {
    let mut merged: HashMap<String, ImportCandidate> = HashMap::new();
    let mut truncated = false;

    for (harness, scan) in scans {
        truncated |= scan.truncated;

        for folder in scan.folders {
            let Ok(real) = roots.folder(&folder.path) else {
                continue;
            };
            let key = real.to_string_lossy().into_owned();
            let row = merged
                .entry(key.clone())
                .or_insert_with(|| ImportCandidate {
                    title: title_of(&real),
                    project_id: projects.get(&key).copied(),
                    path: key,
                    harnesses: Vec::new(),
                    sessions: 0,
                    last_active_ms: 0,
                });

            if !row.harnesses.contains(&harness) {
                row.harnesses.push(harness);
            }

            row.sessions += folder.sessions;
            row.last_active_ms = row.last_active_ms.max(folder.last_active_ms);
        }
    }

    let mut rows: Vec<ImportCandidate> = merged.into_values().collect();

    rows.sort_by(|a, b| (b.last_active_ms, &a.path).cmp(&(a.last_active_ms, &b.path)));

    if rows.len() > CANDIDATE_CAP {
        rows.truncate(CANDIDATE_CAP);
        truncated = true;
    }

    (rows, truncated)
}

fn title_of(folder: &Path) -> String {
    folder.file_name().map_or_else(
        || "/".to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

async fn live_project_paths(app: &App) -> Result<HashMap<String, ProjectId>, OpError> {
    app.store
        .read(|conn| {
            let mut statement =
                conn.prepare("SELECT project_id, path FROM projects WHERE removed_at IS NULL")?;
            let rows = statement.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            let mut found = HashMap::new();

            for row in rows {
                let (id, path) = row?;

                found.insert(path, ProjectId(parse_uuid(&id)?));
            }

            Ok(found)
        })
        .await
}

fn scan_or_skip(store: &dyn SessionStore) -> Result<Option<FolderScan>, SessionError> {
    match store.scan_folders() {
        Ok(scan) => Ok(Some(scan)),
        Err(SessionError::Unsupported) => Ok(None),
        Err(error) => Err(error),
    }
}

/* runs only when asked */
pub async fn scan_candidates(app: &App) -> Result<ImportCandidates, OpError> {
    let mut scans = Vec::new();

    for harness in app.submit.adapters.harnesses() {
        let Some(adapter) = app.submit.adapters.get(harness).cloned() else {
            continue;
        };

        if adapter.sessions().is_none() {
            continue;
        }

        if let Some(scan) = with_sessions(adapter, scan_or_skip).await? {
            scans.push((harness, scan));
        }
    }

    let projects = live_project_paths(app).await?;
    let (candidates, truncated) = merge_candidates(scans, &app.roots, &projects);

    Ok(ImportCandidates {
        environment_id: app.environment_id(),
        host: host_name(),
        candidates,
        truncated,
    })
}

#[cfg(test)]
#[path = "import-candidates-tests.rs"]
mod tests;
