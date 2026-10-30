use markhor_contract::project::ProjectList;
use rusqlite::params;

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;
use crate::project::cursor::{decode_cursor, encode_cursor, page_limit};
use crate::project::row::{PROJECT_COLUMNS, hydrate, project_from_row};
use crate::store::handle::Store;

const DEFAULT_LIMIT: u32 = 50;
const MAX_LIMIT: u32 = 200;
const MAX_QUERY_CHARS: usize = 200;

pub struct ProjectQuery {
    pub q: Option<String>,
    pub cursor: Option<String>,
    pub limit: Option<u32>,
}

/* keyset paging on the activity index; no disk */
pub async fn list_projects(store: &Store, query: ProjectQuery) -> Result<ProjectList, OpError> {
    let limit = page_limit(query.limit, DEFAULT_LIMIT, MAX_LIMIT)?;
    let after = query.cursor.as_deref().map(parse_after).transpose()?;
    let needle = query
        .q
        .filter(|q| !q.trim().is_empty())
        .map(|q| q.trim().to_lowercase());

    if needle
        .as_ref()
        .is_some_and(|q| q.chars().count() > MAX_QUERY_CHARS)
    {
        return Err(OpError::invalid("q is too long"));
    }

    let meta = store.meta();

    store
        .read(move |conn| {
            /* separate forms so the index seeks */
            let range = match after {
                Some(_) => "(last_active_at, project_id) < (?1, ?2)",
                None => "?1 IS NULL AND ?2 IS NULL",
            };
            let sql = format!(
                "SELECT {PROJECT_COLUMNS} FROM projects
                 WHERE removed_at IS NULL AND {range}
                   AND (?3 IS NULL OR instr(lower(name), ?3) > 0)
                 ORDER BY last_active_at DESC, project_id DESC LIMIT ?4"
            );
            let (at, id) = after.unzip();
            let mut statement = conn.prepare_cached(&sql)?;
            let rows = statement
                .query_map(params![at, id, needle, limit + 1], project_from_row)?
                .collect::<Result<Vec<_>, _>>()?;
            let more = rows.len() > limit as usize;
            let mut projects = Vec::new();

            for (row, _) in rows.into_iter().take(limit as usize) {
                projects.push(hydrate(conn, row)?);
            }

            let next_cursor = match projects.last() {
                Some(last) if more => Some(encode_cursor(&format!(
                    "{}\n{}",
                    last.last_active_at, last.project_id
                ))),
                _ => None,
            };

            Ok(ProjectList {
                environment_id: meta.environment_id,
                projects,
                next_cursor,
            })
        })
        .await
}

fn parse_after(cursor: &str) -> Result<(String, String), OpError> {
    let bad = || OpError::invalid("cursor is not one this server made");
    let text = decode_cursor(cursor)?;
    let (at, id) = text.split_once('\n').ok_or_else(bad)?;
    let id = parse_uuid(id).map_err(|_| bad())?;

    Ok((at.to_owned(), id.to_string()))
}
