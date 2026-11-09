use markhor_contract::handoff::{BriefView, HandoffPreview};
use markhor_contract::ids::ConversationId;

use crate::handoff::brief::Built;
use crate::handoff::build::prepare;
use crate::handoff::dispatch::{TOO_LONG_TEXT, home_dir};
use crate::handoff::git_note::git_note;
use crate::op_error::OpError;
use crate::store::handle::Store;

/* exactly what the first turn would send */
pub async fn preview_handoff(
    store: &Store,
    chat: ConversationId,
) -> Result<HandoffPreview, OpError> {
    let environment_id = store.meta().environment_id;
    let home = home_dir()?;
    let git = git_note(store, chat).await?;

    store
        .read(move |conn| {
            let Some(prepared) = prepare(conn, chat, None, (&home, git.as_deref()))? else {
                return Ok(HandoffPreview {
                    environment_id,
                    pending: None,
                    brief: None,
                    refusal: None,
                });
            };
            let (brief, refusal) = match prepared.built {
                Built::Nothing => (None, None),
                Built::TooLong => (None, Some(TOO_LONG_TEXT.to_owned())),
                Built::Brief(brief) => (
                    Some(BriefView {
                        text: brief.text,
                        tokens: brief.tokens,
                        budget_tokens: prepared.budget_tokens,
                        omitted_turns: brief.omitted_turns,
                    }),
                    None,
                ),
            };

            Ok(HandoffPreview {
                environment_id,
                pending: Some(prepared.pending.switch),
                brief,
                refusal,
            })
        })
        .await
}
