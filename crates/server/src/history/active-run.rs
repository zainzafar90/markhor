use markhor_contract::block::ActiveRun;
use markhor_contract::ids::{CommandId, ConversationId, RunId};
use rusqlite::{OptionalExtension, Transaction, params};

use crate::command::active::active_statuses;
use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

/* journal holds start time; no run row exists */
const ACTIVE_RUN_SQL: &str = concat!(
    "
SELECT s.run_id, json_extract(j.envelope, '$.at'), s.command_id
FROM command_states s
JOIN journal j ON j.command_id = s.command_id AND j.type = 'run.started'
WHERE s.conversation_id = ?1 AND s.status IN ",
    active_statuses!(),
    "
  AND s.run_id IS NOT NULL
ORDER BY j.seq DESC LIMIT 1"
);

pub fn read_active_run(
    tx: &Transaction<'_>,
    conversation_id: ConversationId,
) -> Result<Option<ActiveRun>, OpError> {
    let row = tx
        .query_row(
            ACTIVE_RUN_SQL,
            params![conversation_id.to_string()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;

    row.map(|(run_id, started_at, command_id)| {
        Ok(ActiveRun {
            run_id: RunId(parse_uuid(&run_id)?),
            started_at,
            command_id: Some(CommandId(parse_uuid(&command_id)?)),
        })
    })
    .transpose()
}
