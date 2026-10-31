use std::path::PathBuf;

use markhor_contract::ids::{ConversationId, NativeSessionId};
use markhor_contract::session_import::{ImportInfo, ImportStatusReply};
use markhor_contract::session_lines::modified_ms;
use markhor_contract::session_store::OPEN_WINDOW_MS;
use rusqlite::{OptionalExtension, params};

use crate::command::active::active_statuses;
use crate::command::receipt::parse_harness;
use crate::import::list::now_ms;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::server_app::App;

/* the agent writes a moment after Markhor's last event */
const OWN_WRITE_SLACK_MS: u64 = 5_000;

pub struct Activity {
    pub file_ms: Option<u64>,
    pub markhor_ms: Option<u64>,
    pub run_active: bool,
    pub now_ms: u64,
}

/* advice only: written lately, and not by Markhor */
pub fn terminal_active(activity: &Activity) -> bool {
    let Some(file_ms) = activity.file_ms else {
        return false;
    };

    let recent = activity.now_ms.saturating_sub(file_ms) < OPEN_WINDOW_MS;

    let after_markhor = activity
        .markhor_ms
        .is_none_or(|markhor| file_ms > markhor + OWN_WRITE_SLACK_MS);

    recent && after_markhor && !activity.run_active
}

pub async fn import_status(
    app: &App,
    conversation_id: ConversationId,
) -> Result<ImportStatusReply, OpError> {
    let stored = app
        .store
        .read(move |conn| {
            let row = conn.query_row(
                concat!("SELECT i.harness, i.native_session_id, i.shown, i.total, i.imported_at,
                     i.source_path,
                     CAST((julianday(c.last_activity_at) - 2440587.5) * 86400000 AS INTEGER),
                     EXISTS (SELECT 1 FROM command_states q WHERE q.conversation_id = c.conversation_id
                             AND q.status IN ", active_statuses!(), ")
                 FROM conversations c
                 LEFT JOIN imported_sessions i ON i.conversation_id = c.conversation_id
                 WHERE c.conversation_id = ?1"),
                params![conversation_id.to_string()],
                |row| {
                    Ok((
                        row.get::<_, Option<String>>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        [row.get::<_, Option<i64>>(2)?, row.get(3)?, row.get(6)?],
                        [row.get::<_, Option<String>>(4)?, row.get(5)?],
                        row.get::<_, bool>(7)?,
                    ))
                },
            );

            Ok(row.optional()?)
        })
        .await?;

    let Some((harness, native, [shown, total, last], [at, path], run_active)) = stored else {
        return Err(OpError::not_found("conversation not found"));
    };

    let import = match (harness, native, shown, total, at, path) {
        (Some(harness), Some(native), Some(shown), Some(total), Some(at), Some(path)) => {
            let shown = to_u64(shown)?;
            let activity = Activity {
                file_ms: std::fs::metadata(PathBuf::from(path))
                    .ok()
                    .map(|m| modified_ms(&m)),
                markhor_ms: last.and_then(|last| u64::try_from(last).ok()),
                run_active,
                now_ms: now_ms(),
            };

            Some(ImportInfo {
                harness: parse_harness(&harness)?,
                native_session_id: NativeSessionId(native),
                shown,
                skipped: to_u64(total)?.saturating_sub(shown),
                imported_at: at,
                terminal_active: terminal_active(&activity),
            })
        }
        _ => None,
    };

    Ok(ImportStatusReply {
        environment_id: app.environment_id(),
        conversation_id,
        import,
    })
}
