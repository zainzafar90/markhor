use markhor_contract::event::{Event, TitleSource};
use markhor_contract::ids::ConversationId;
use markhor_contract::write::{ConversationRenamedReply, RenameConversation};
use rusqlite::{Connection, OptionalExtension, params};

use crate::conversation::input::checked_title;
use crate::conversation::title::{title_source_text, titled_event};
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::transfer::moves::refuse_if_leaving;

const MAX_RENAME_CHARS: usize = 120;

/* the same user title again journals nothing */
pub async fn rename_conversation(
    store: &Store,
    conversation_id: ConversationId,
    body: RenameConversation,
) -> Result<ConversationRenamedReply, OpError> {
    let title = checked_title(&body.title, MAX_RENAME_CHARS)?;
    let meta = store.meta();

    store
        .write(move |tx| {
            refuse_if_leaving(tx, conversation_id)?;

            let replayed = has_user_title(tx, conversation_id, &title)?;

            if !replayed {
                tx.execute(
                    "UPDATE conversations SET title = ?2, title_source = ?3
                     WHERE conversation_id = ?1",
                    params![
                        conversation_id.to_string(),
                        title,
                        title_source_text(TitleSource::User)
                    ],
                )?;

                let event = Event::ConversationTitled {
                    title: title.clone(),
                    source: TitleSource::User,
                };

                append(tx, meta, &now(tx)?, titled_event(conversation_id, event))?;
            }

            Ok(ConversationRenamedReply {
                environment_id: meta.environment_id,
                replayed,
                conversation_id,
                title,
            })
        })
        .await
}

fn has_user_title(conn: &Connection, id: ConversationId, title: &str) -> Result<bool, OpError> {
    let row: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT title, title_source FROM conversations WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let Some((current, source)) = row else {
        return Err(OpError::not_found("conversation not found"));
    };

    Ok(current == title && source.as_deref() == Some(title_source_text(TitleSource::User)))
}
