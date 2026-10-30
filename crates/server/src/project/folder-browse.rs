use std::path::Path;

use markhor_contract::browse::{BrowseEntry, BrowsePage};
use markhor_contract::ids::EnvironmentId;

use crate::op_error::OpError;
use crate::project::cursor::{decode_cursor, encode_cursor, page_limit};
use crate::project::paths::{WorkspaceRoots, existing_folder, path_text, relative_parts};

const DEFAULT_LIMIT: u32 = 200;
const MAX_LIMIT: u32 = 500;

pub struct BrowseQuery {
    pub path: Option<String>,
    pub q: Option<String>,
    pub cursor: Option<String>,
    pub limit: Option<u32>,
}

struct Child {
    key: (String, String),
    is_link: bool,
    is_dir: bool,
}

/* one directory read per page, never recursive */
pub async fn browse_folder(
    roots: WorkspaceRoots,
    environment_id: EnvironmentId,
    query: BrowseQuery,
) -> Result<BrowsePage, OpError> {
    let limit = page_limit(query.limit, DEFAULT_LIMIT, MAX_LIMIT)? as usize;
    let relative = relative_parts(query.path.as_deref().unwrap_or(""))?;
    let after = query.cursor.as_deref().map(decode_cursor).transpose()?;
    let needle = query.q.map(|q| q.trim().to_lowercase());

    tokio::task::spawn_blocking(move || {
        let folder = existing_folder(&roots.home.join(&relative))?;

        roots.inside_home(&folder)?;

        let mut children = read_children(&folder)?;

        children.sort_by(|left, right| left.key.cmp(&right.key));

        let after = after.map(|name| sort_key(&name));
        let candidates = children.into_iter().filter(|child| {
            let wanted = needle.as_deref().is_none_or(|q| child.key.0.contains(q));
            let later = after.as_ref().is_none_or(|after| child.key > *after);

            wanted && later
        });
        let mut entries = Vec::new();
        let mut next_cursor = None;

        for child in candidates {
            if entries.len() == limit {
                next_cursor = entries
                    .last()
                    .map(|entry: &BrowseEntry| encode_cursor(&entry.name));
                break;
            }

            if let Some(entry) = entry_for(&roots, &folder, child) {
                entries.push(entry);
            }
        }

        Ok(BrowsePage {
            environment_id,
            home: path_text(&roots.home)?,
            path: path_text(&relative)?,
            entries,
            next_cursor,
        })
    })
    .await
    .map_err(|join| OpError::Persistence(format!("browse task failed: {join}")))?
}

fn read_children(folder: &Path) -> Result<Vec<Child>, OpError> {
    let reader = std::fs::read_dir(folder)
        .map_err(|error| OpError::Persistence(format!("cannot read the folder: {error}")))?;
    let mut children = Vec::new();

    for entry in reader.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };

        if name.starts_with('.') {
            continue;
        }

        let Ok(kind) = entry.file_type() else {
            continue;
        };

        children.push(Child {
            key: sort_key(&name),
            is_link: kind.is_symlink(),
            is_dir: kind.is_dir(),
        });
    }

    Ok(children)
}

/* links followed; outside home or dangling: skipped */
fn entry_for(roots: &WorkspaceRoots, folder: &Path, child: Child) -> Option<BrowseEntry> {
    let path = folder.join(&child.key.1);
    let is_dir = if child.is_link {
        let target = std::fs::canonicalize(&path).ok()?;

        roots.inside_home(&target).ok()?;
        target.is_dir()
    } else {
        child.is_dir
    };

    Some(BrowseEntry {
        is_git_repo: is_dir && path.join(".git").exists(),
        is_dir,
        name: child.key.1,
    })
}

fn sort_key(name: &str) -> (String, String) {
    (name.to_lowercase(), name.to_owned())
}
