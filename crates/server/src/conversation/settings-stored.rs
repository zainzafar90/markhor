use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::parse_harness;
use crate::conversation::controls::{parse_mode, parse_plan};
use crate::conversation::settings::{SETTINGS_REVISION, parse_subagents};
use crate::conversation::settings_options::parse_options;
use crate::conversation::settings_values::SettingValues;
use crate::journal::append::to_u64;
use crate::op_error::OpError;

pub struct Stored {
    pub current: SettingValues,
    pub harness: Harness,
    /* the agent already holds a cached session */
    pub started: bool,
    pub revision: u64,
}

type Row = ([String; 6], bool, i64, Option<String>);

pub fn stored_settings(conn: &Connection, id: ConversationId) -> Result<Stored, OpError> {
    let row: Option<Row> = conn
        .query_row(
            &format!(
                "SELECT subagents, default_model, permission_mode, plan, effort, harness,
                     resume_session_id IS NOT NULL, {SETTINGS_REVISION}, agent_options
                 FROM conversations c WHERE conversation_id = ?1"
            ),
            params![id.to_string()],
            |row| {
                let texts = [
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ];

                Ok((texts, row.get(6)?, row.get(7)?, row.get(8)?))
            },
        )
        .optional()?;

    let Some(([subagents, default_model, mode, plan, effort, harness], started, revision, options)) =
        row
    else {
        return Err(OpError::not_found("conversation not found"));
    };

    Ok(Stored {
        current: SettingValues {
            subagents: parse_subagents(&subagents)?,
            default_model,
            permission_mode: parse_mode(&mode)?,
            plan: parse_plan(&plan)?,
            effort,
            agent_options: parse_options(options.as_deref())?,
        },
        harness: parse_harness(&harness)?,
        started,
        revision: to_u64(revision)?,
    })
}
