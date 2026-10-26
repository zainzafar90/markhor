use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::{CommandId, ConversationId, ScheduleTaskId};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;
use crate::push::notice::PushNotice;
use crate::push::watch::notify_away;
use crate::schedule::claim::Claim;
use crate::schedule::task_row::TaskRow;
use crate::server_app::App;

const DAY_SECONDS: i64 = 86_400;

/* true once per task per day; the day is recorded here */
pub fn once_a_day(conn: &Connection, task_id: ScheduleTaskId, now: i64) -> Result<bool, OpError> {
    let changed = conn.execute(
        "UPDATE schedule_tasks SET notice_day = ?2
         WHERE task_id = ?1 AND (notice_day IS NULL OR notice_day <> ?2)",
        params![task_id.to_string(), now.div_euclid(DAY_SECONDS)],
    )?;

    Ok(changed == 1)
}

/* the task a run's command belongs to, for the push title */
pub fn task_title(
    conn: &Connection,
    command_id: Option<CommandId>,
) -> Result<Option<String>, OpError> {
    let Some(command_id) = command_id else {
        return Ok(None);
    };
    let name = conn
        .query_row(
            "SELECT t.name FROM schedule_runs r JOIN schedule_tasks t ON t.task_id = r.task_id
             WHERE r.command_id = ?1",
            [command_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(name)
}

/* a chat the notice can open: the target, else the last run's */
fn chat_to_open(conn: &Connection, task: &TaskRow) -> Result<Option<ConversationId>, OpError> {
    let found: Option<String> = conn
        .query_row(
            "SELECT conversation_id FROM schedule_runs
             WHERE task_id = ?1 AND conversation_id IS NOT NULL ORDER BY due_at DESC LIMIT 1",
            [task.task_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    found
        .map(|id| parse_uuid(&id).map(ConversationId))
        .transpose()
}

/* no error text: lock screens show it */
pub async fn send_notice(app: &App, claim: &Claim, body: &str) {
    let task = claim.task.clone();
    let looked = app.store.read(move |conn| chat_to_open(conn, &task)).await;
    let chat = match looked {
        Ok(chat) => chat.or(claim.run.conversation_id),
        Err(error) => {
            tracing::warn!(%error, "scheduled notice skipped; cannot read the task");

            return;
        }
    };
    let Some(conversation_id) = chat else {
        tracing::debug!(task_id = %claim.task.task_id, "scheduled notice has no chat to open");

        return;
    };
    let notice = PushNotice {
        conversation_id,
        title: claim.task.name.clone(),
        body: body.to_owned(),
        tag: format!("zenro:schedule:{}", claim.task.task_id),
    };

    notify_away(&app.push, notice).await;
}
