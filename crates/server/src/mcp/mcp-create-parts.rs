use std::path::Path;

use zenro_contract::chat_group::{CreateChatGroup, GroupPlacement, GroupTarget};
use zenro_contract::ids::GroupId;

use crate::conversation::title::auto_title;
use crate::fan_out::plan::PlannedTarget;
use crate::mcp::create_check::{Fresh, Ids, Request};
use crate::mcp::failure::{McpFailure, McpResult};
use crate::worktree::add::{AddedWorktree, add_worktree};

const FALLBACK_TITLE: &str = "Agent task";

pub async fn prepare(
    request: &Request,
    ids: Ids,
    fresh: &Fresh,
) -> McpResult<Option<AddedWorktree>> {
    if request.placement != GroupPlacement::Worktree {
        return Ok(None);
    }

    match add_worktree(Path::new(&fresh.project.path), ids.chat).await {
        Ok(added) => Ok(Some(added)),
        Err(error) => {
            tracing::info!(%error, "mcp child worktree refused");

            Err(McpFailure::refused(format!(
                "could not make a worktree: {error}"
            )))
        }
    }
}

/* the one-chat shape the group start path already understands */
pub fn synthetic_body(
    request: &Request,
    ids: Ids,
    project: &zenro_contract::project::Project,
) -> CreateChatGroup {
    CreateChatGroup {
        group_id: GroupId(uuid::Uuid::nil()),
        text: request.prompt.clone(),
        project_id: Some(project.project_id),
        placement: request.placement,
        targets: vec![GroupTarget {
            conversation_id: ids.chat,
            command_id: ids.command,
            harness: request.harness,
            model: request.model.clone(),
            effort: request.effort.clone(),
            permission_mode: None,
        }],
        attachments: Vec::new(),
        images_as_files: false,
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
