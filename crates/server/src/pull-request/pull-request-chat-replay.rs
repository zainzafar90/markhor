use markhor_contract::ids::{ProjectId, WorktreeId};
use markhor_contract::pull_request_chat::OpenPrChat;
use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::write::{ConversationCreatedReply, ConversationMode, CreateConversation};

use crate::conversation::existing::replay;
use crate::op_error::OpError;
use crate::project::row::find_project;
use crate::server_app::App;

const TITLE_CAP: usize = 100;

fn title_of(header: &PrHeader) -> String {
    let title = format!("PR #{} {}", header.number, header.title);

    title.chars().take(TITLE_CAP).collect()
}

#[derive(Default)]
pub struct Target {
    pub base: Option<String>,
    pub branch: Option<String>,
    pub reuse: Option<WorktreeId>,
}

pub fn request_of(
    body: OpenPrChat,
    project_id: ProjectId,
    header: &PrHeader,
    target: Target,
) -> CreateConversation {
    CreateConversation {
        conversation_id: body.conversation_id,
        title: Some(title_of(header)),
        cwd: None,
        harness: None,
        acp_agent: None,
        project_id: Some(project_id),
        mode: Some(ConversationMode::Worktree),
        subagents: None,
        base: target.base,
        branch: target.branch,
        reuse_worktree: target.reuse,
    }
}

/* an identical open may have made the chat while this one waited */
pub async fn replay_or(
    app: &App,
    project: ProjectId,
    request: CreateConversation,
    failure: OpError,
) -> Result<ConversationCreatedReply, OpError> {
    let meta = app.store.meta();
    let earlier = app
        .store
        .read(move |conn| {
            let Some(stored) = find_project(conn, project)? else {
                return Ok(None);
            };

            replay(conn, meta, &request, stored.project.default_harness)
        })
        .await?;

    earlier.ok_or(failure)
}
