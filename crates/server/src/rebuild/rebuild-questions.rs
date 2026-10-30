use markhor_contract::block::question_block_id;
use markhor_contract::ids::QuestionId;
use markhor_contract::question::{AgentQuestion, AnswerItem, QuestionStatus};
use rusqlite::{Connection, params};

use crate::history::block_write::{BlockRow, insert_block};
use crate::op_error::OpError;
use crate::question::row::status_text;
use crate::rebuild::blocks::EventRow;

/* native_id is not journaled; the row keeps it */
pub fn question_block(
    conn: &Connection,
    row: &EventRow,
    question_id: QuestionId,
    questions: Vec<AgentQuestion>,
) -> Result<(), OpError> {
    let updated = conn.execute(
        "UPDATE questions SET questions = ?2, asked_at = ?3, status = 'pending', answers = '[]',
             answered_at = NULL
         WHERE question_id = ?1 AND run_id = ?4 AND command_id = ?5",
        params![
            question_id.to_string(),
            serde_json::to_string(&questions)?,
            row.at,
            row.run()?.to_string(),
            row.command()?.to_string(),
        ],
    )?;

    one_question(question_id, updated)?;

    let block = BlockRow {
        block_id: question_block_id(question_id).0,
        command_id: row.command_id,
        run_id: row.run_id,
        kind: "question",
        ..BlockRow::default()
    };

    insert_block(conn, row.conversation_id, block)
}

pub fn answer_question(
    conn: &Connection,
    row: &EventRow,
    question_id: QuestionId,
    status: QuestionStatus,
    answers: Vec<AnswerItem>,
) -> Result<(), OpError> {
    let updated = conn.execute(
        "UPDATE questions SET status = ?2, answers = ?3, answered_at = ?4 WHERE question_id = ?1",
        params![
            question_id.to_string(),
            status_text(status),
            serde_json::to_string(&answers)?,
            row.at,
        ],
    )?;

    one_question(question_id, updated)
}

fn one_question(question_id: QuestionId, updated: usize) -> Result<(), OpError> {
    if updated != 1 {
        return Err(OpError::Persistence(format!(
            "question {question_id} is journaled but has no stored row to keep its native id"
        )));
    }

    Ok(())
}
