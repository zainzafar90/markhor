use std::path::Path;

use markhor_contract::ids::ProjectId;
use markhor_contract::project_icon::{
    ICON_EMOJI_MAX_CHARS, ICON_FILE_MAX_BYTES, IconChoice, ProjectIconChoice,
};
use rusqlite::{Connection, params};

use crate::files::image::read_image;
use crate::files::open::Pin;
use crate::files::read::relative_file;
use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::worktree::config::{get, put};

fn key(project: ProjectId) -> String {
    format!("icon:{project}")
}

pub fn icon_of(conn: &Connection, project: ProjectId) -> Result<Option<IconChoice>, OpError> {
    get(conn, &key(project))?
        .map(|text| {
            serde_json::from_str(&text)
                .map_err(|error| OpError::Persistence(format!("project icon: {error}")))
        })
        .transpose()
}

pub fn root_and_icon(
    conn: &Connection,
    project: ProjectId,
) -> Result<(String, Option<IconChoice>), OpError> {
    Ok((live_project(conn, project)?.path, icon_of(conn, project)?))
}

pub fn live_icons(conn: &Connection) -> Result<Vec<ProjectIconChoice>, OpError> {
    let mut query = conn.prepare(
        "SELECT p.project_id, s.value FROM projects p
         JOIN worktree_settings s ON s.key = 'icon:' || p.project_id
         WHERE p.removed_at IS NULL ORDER BY p.project_id",
    )?;
    let rows = query
        .query_map(params![], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    rows.into_iter()
        .map(|(id, text)| {
            Ok(ProjectIconChoice {
                project_id: ProjectId(crate::command::receipt::parse_uuid(&id)?),
                icon: serde_json::from_str(&text)
                    .map_err(|error| OpError::Persistence(format!("project icon: {error}")))?,
            })
        })
        .collect()
}

pub fn store_icon(
    conn: &Connection,
    project: ProjectId,
    icon: Option<&IconChoice>,
) -> Result<(), OpError> {
    let text = icon
        .map(serde_json::to_string)
        .transpose()
        .map_err(|error| OpError::Persistence(format!("project icon: {error}")))?;

    put(conn, &key(project), text.as_deref())
}

/* file icons are read inside the project folder */
pub fn check_icon(root: &Path, icon: &IconChoice) -> Result<(), OpError> {
    match icon {
        IconChoice::Emoji { emoji } => check_emoji(emoji),
        IconChoice::File { path } => check_file(root, path),
    }
}

fn check_emoji(emoji: &str) -> Result<(), OpError> {
    let plain = |ch: char| ch.is_ascii_alphanumeric() || ch.is_whitespace() || ch.is_control();

    if emoji.is_empty() || emoji.chars().count() > ICON_EMOJI_MAX_CHARS || emoji.chars().any(plain)
    {
        return Err(OpError::invalid("pick one emoji for the icon"));
    }

    Ok(())
}

fn check_file(root: &Path, path: &str) -> Result<(), OpError> {
    let image = read_image(root, Pin::Trusted, &relative_file(path)?)?;

    if image.size > ICON_FILE_MAX_BYTES {
        return Err(OpError::invalid("that image is too big for an icon"));
    }

    Ok(())
}

#[cfg(test)]
#[path = "project-icon-tests.rs"]
mod tests;
