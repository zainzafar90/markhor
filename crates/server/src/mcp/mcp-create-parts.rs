/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/ThreadLaunchService.ts */

use std::path::Path;

use markhor_contract::chat_group::{CreateChatGroup, GroupPlacement, GroupTarget};
use markhor_contract::ids::{ConversationId, GroupId};
use markhor_contract::project::Project;
use rusqlite::Connection;

use crate::chat_group::plan::PlannedTarget;
use crate::conversation::title::auto_title;
use crate::mcp::create_check::{Fresh, Ids, Request};
use crate::mcp::failure::{McpFailure, McpResult};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::add::{AddRequest, AddedWorktree, add_worktree};
use crate::worktree::config::{env_copy_of, load_config};

const FALLBACK_TITLE: &str = "Agent task";

pub async fn prepare(
    store: &Store,
    request: &Request,
    ids: Ids,
    fresh: &Fresh,
) -> McpResult<Option<AddedWorktree>> {
    if request.placement != GroupPlacement::Worktree {
        return Ok(None);
    }

    let project_id = fresh.project.project_id;
    let loaded = store
        .read(move |conn| Ok((load_config(conn)?, env_copy_of(conn, project_id)?)))
        .await
        .map_err(McpFailure::from)?;
    let branch_title = auto_title(&request.prompt);
    let add = AddRequest {
        project: Path::new(&fresh.project.path),
        project_id,
        conversation_id: ids.chat,
        title: branch_title.as_deref(),
        base: None,
        config: &loaded.0,
        copy_paths: &loaded.1,
    };

    match add_worktree(add).await {
        Ok(added) => Ok(Some(added)),
        Err(error) => {
            tracing::info!(%error, "mcp child worktree refused");

            Err(McpFailure::refused(format!(
                "could not make a worktree: {error}"
            )))
        }
    }
}

/* same-folder child runs where caller runs, not root */
pub fn folder_project(
    conn: &Connection,
    parent: ConversationId,
    request: &Request,
    project: &Project,
) -> Result<Project, OpError> {
    if request.placement != GroupPlacement::InFolder {
        return Ok(project.clone());
    }

    let cwd: String = conn.query_row(
        "SELECT cwd FROM conversations WHERE conversation_id = ?1",
        [parent.to_string()],
        |row| row.get(0),
    )?;

    if !Path::new(&cwd).starts_with(&project.path) {
        return Err(OpError::invalid("your folder is outside this project"));
    }

    Ok(Project {
        path: cwd,
        ..project.clone()
    })
}

/* one-chat shape the group start path understands */
pub fn synthetic_body(request: &Request, ids: Ids, project: &Project) -> CreateChatGroup {
    CreateChatGroup {
        group_id: GroupId(uuid::Uuid::nil()),
        text: request.prompt.clone(),
        project_id: Some(project.project_id),
        placement: request.placement,
        targets: vec![GroupTarget {
            conversation_id: ids.chat,
            command_id: ids.command,
            harness: request.harness,
            acp_agent: request.acp_agent.clone(),
            model: request.model.clone(),
            effort: request.effort.clone(),
            permission_mode: None,
        }],
        attachments: Vec::new(),
        images_as_files: false,
        base: None,
    }
}

pub fn planned_target(body: &CreateChatGroup, request: &Request, fresh: &Fresh) -> PlannedTarget {
    let title = auto_title(&request.prompt).unwrap_or_else(|| FALLBACK_TITLE.to_owned());

    PlannedTarget {
        target: body.targets[0].clone(),
        label: title.clone(),
        title,
        settings: fresh.settings.clone(),
    }
}
