use markhor_contract::block::question_block_id;
use markhor_contract::event::Event;
use markhor_contract::ids::QuestionId;
use markhor_contract::question::AgentQuestion;
use rusqlite::{Connection, params};

use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;

/* question row, block and event commit together */
pub fn record_question(
    conn: &Connection,
    scope: &RunScope,
    native_id: String,
    questions: Vec<AgentQuestion>,
) -> Result<(), OpError> {
    let at = now(conn)?;
    let question_id = QuestionId::new_v7();
    let inserted = conn.execute(
        "INSERT INTO questions (question_id, conversation_id, command_id, run_id, native_id,
             questions, status, asked_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'pending', ?7)
         ON CONFLICT (run_id, native_id) DO NOTHING",
        params![
            question_id.to_string(),
            scope.conversation_id.to_string(),
            scope.command_id.to_string(),
            scope.run_id.to_string(),
            native_id,
            serde_json::to_string(&questions)?,
            at,
        ],
    )?;

    if inserted == 0 {
        tracing::warn!(run_id = %scope.run_id, %native_id, "duplicate question ignored");

        return Ok(());
    }

    let row = BlockRow {
        block_id: question_block_id(question_id).0,
        command_id: Some(scope.command_id),
        run_id: Some(scope.run_id),
        kind: "question",
        ..BlockRow::default()
    };

    insert_block(conn, scope.conversation_id, row)?;

    let event = Event::RunQuestionAsked {
        question_id,
        questions,
    };

    scope.journal(conn, &at, event)
}
