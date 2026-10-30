use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::terminal::{MAX_PER_CHAT, MAX_PER_SERVER, TerminalInfo};

use crate::op_error::OpError;
use crate::terminal::registry::{OpenSpec, Opened, State};
use crate::terminal::session::Running;

/* a replayed open, or a shell that is running but not yet recorded */
pub(super) enum Started {
    Known(Opened),
    New(Running),
}

pub(super) fn known_terminal(
    state: &State,
    spec: &OpenSpec,
) -> Result<Option<TerminalInfo>, OpError> {
    let known = state
        .live
        .get(&spec.id)
        .map(|session| session.info())
        .or_else(|| state.ended.get(&spec.id).cloned());

    match known {
        Some(info) if info.conversation_id != spec.conversation => Err(OpError::rejected(
            ErrorCode::CommandIdConflict,
            "terminal_id was already used for another chat",
        )),
        other => Ok(other),
    }
}

/* refused, never cut: the oldest shell is not ended to make room */
pub(super) fn check_caps(state: &State, conversation: ConversationId) -> Result<(), OpError> {
    let in_chat = state
        .live
        .values()
        .filter(|session| session.conversation == conversation)
        .count();

    if in_chat >= MAX_PER_CHAT {
        return Err(OpError::rejected(
            ErrorCode::TerminalLimit,
            format!("this chat already has {MAX_PER_CHAT} terminals"),
        ));
    }

    if state.live.len() >= MAX_PER_SERVER {
        return Err(OpError::rejected(
            ErrorCode::TerminalLimit,
            format!("this server already has {MAX_PER_SERVER} terminals"),
        ));
    }

    Ok(())
}
