use std::future::Future;

use markhor_contract::event::Event;
use markhor_contract::git_action::{GitActionKind, GitPhase, GitPhaseState, GitProgress};
use markhor_contract::ids::ConversationId;

use crate::journal::append::{append_quiet, now};
use crate::op_error::OpError;
use crate::store::handle::Store;

/* a lost progress row never stops the git work behind it */
async fn note(
    store: &Store,
    id: ConversationId,
    action: GitActionKind,
    phase: GitPhase,
    state: GitPhaseState,
) {
    let meta = store.meta();
    let event = Event::GitProgress(GitProgress {
        action,
        phase,
        state,
    });
    let written = store
        .write(move |tx| append_quiet(tx, meta, &now(tx)?, id, event).map(|_| ()))
        .await;

    if let Err(error) = written {
        tracing::warn!(conversation_id = %id, %error, "could not journal git progress");
    }
}

/* started, then done or failed, around one step */
pub async fn phase<T>(
    store: &Store,
    id: ConversationId,
    action: GitActionKind,
    phase: GitPhase,
    work: impl Future<Output = Result<T, OpError>>,
) -> Result<T, OpError> {
    note(store, id, action, phase, GitPhaseState::Started).await;

    let result = work.await;
    let state = match &result {
        Ok(_) => GitPhaseState::Done,
        Err(_) => GitPhaseState::Failed,
    };

    note(store, id, action, phase, state).await;

    result
}
