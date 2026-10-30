use markhor_contract::block::ConversationStatus;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::{ConversationCreatedReply, CreateConversation};

use crate::demo::demo_actions::Rejection;
use crate::demo::demo_ids::at;
use crate::demo::demo_state::DemoState;
use crate::session::session_clock::now_ms;

/* the new chat starts running so the demo streams a reply into it */
pub fn create(
    state: &mut DemoState,
    body: &CreateConversation,
) -> Result<ConversationCreatedReply, Rejection> {
    let harness = body
        .harness
        .unwrap_or(markhor_contract::harness::Harness::Claude);
    let base = state
        .chats
        .first()
        .cloned()
        .ok_or((ErrorCode::Invalid, "no template"))?;
    let mut chat = base;

    chat.conversation_id = body.conversation_id;
    chat.title = body.title.clone().unwrap_or_else(|| "New chat".to_owned());
    chat.harness = harness;
    chat.status = ConversationStatus::Running;
    chat.attention = None;
    chat.pending_ask = None;
    chat.last_run_outcome = None;
    chat.worktree_id = None;
    chat.project_id = body.project_id;
    chat.output_seq = 1;
    chat.marks.seen_seq = 1;
    chat.marks.pinned = false;
    chat.marks.snooze = None;
    chat.last_activity_at = at(now_ms(), 0).map_err(|_| (ErrorCode::Invalid, "time"))?;

    let reply = ConversationCreatedReply {
        environment_id: state.environment_id,
        replayed: false,
        conversation_id: chat.conversation_id,
        title: chat.title.clone(),
        cwd: String::new(),
        default_model: "default".to_owned(),
        harness,
        project_id: body.project_id,
        worktree_id: None,
        subagents: Subagents::On,
        acp_agent: None,
        base_fetch: None,
    };

    state.chats.insert(0, chat);

    Ok(reply)
}
