use markhor_contract::block::BlockKind;
use markhor_contract::event::Event;
use markhor_contract::ids::{CommandId, ConversationId, QuestionId, RunId};
use markhor_contract::question::{AnswerItem, QuestionStatus};
use rusqlite::{Connection, Row};

use crate::command::receipt::parse_uuid;
use crate::journal::append::{NewEvent, append};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

pub const SCOPE_COLUMNS: &str =
    "question_id, conversation_id, command_id, run_id, native_id, answers";

#[derive(Debug, Clone)]
pub struct QuestionScope {
    pub question_id: QuestionId,
    pub conversation_id: ConversationId,
    pub command_id: CommandId,
    pub run_id: RunId,
    pub native_id: String,
    pub answers: Vec<AnswerItem>,
}

pub type RawScope = (String, String, String, String, String, String);

pub fn read_scope(row: &Row<'_>) -> rusqlite::Result<RawScope> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
    ))
}

pub fn into_scope(raw: RawScope) -> Result<QuestionScope, OpError> {
    let (question_id, conversation_id, command_id, run_id, native_id, answers) = raw;

    Ok(QuestionScope {
        question_id: QuestionId(parse_uuid(&question_id)?),
        conversation_id: ConversationId(parse_uuid(&conversation_id)?),
        command_id: CommandId(parse_uuid(&command_id)?),
        run_id: RunId(parse_uuid(&run_id)?),
        native_id,
        answers: serde_json::from_str(&answers)?,
    })
}

pub fn journal_answered(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    scope: &QuestionScope,
    status: QuestionStatus,
) -> Result<(), OpError> {
    let new = NewEvent {
        conversation_id: scope.conversation_id,
        run_id: Some(scope.run_id),
        command_id: Some(scope.command_id),
        event: Event::RunQuestionAnswered {
            question_id: scope.question_id,
            status,
            answers: scope.answers.clone(),
        },
    };

    append(conn, meta, at, new).map(|_| ())
}

pub fn status_text(status: QuestionStatus) -> &'static str {
    match status {
        QuestionStatus::Pending => "pending",
        QuestionStatus::Answered => "answered",
        QuestionStatus::Skipped => "skipped",
        QuestionStatus::Expired => "expired",
    }
}

pub fn parse_question_status(text: &str) -> Result<QuestionStatus, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown stored question status {text}")))
}

/* the block's state lives in the questions row */
pub fn question_kind(
    question_id: Option<String>,
    questions: Option<String>,
    status: Option<String>,
    answers: Option<String>,
) -> Result<BlockKind, OpError> {
    let (Some(question_id), Some(questions), Some(status), Some(answers)) =
        (question_id, questions, status, answers)
    else {
        return Err(OpError::Persistence(
            "question block has no stored question row".to_owned(),
        ));
    };

    Ok(BlockKind::Question {
        question_id: QuestionId(parse_uuid(&question_id)?),
        questions: serde_json::from_str(&questions)?,
        status: parse_question_status(&status)?,
        answers: serde_json::from_str(&answers)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_status_text_round_trips() {
        for status in [
            QuestionStatus::Pending,
            QuestionStatus::Answered,
            QuestionStatus::Skipped,
            QuestionStatus::Expired,
        ] {
            assert_eq!(
                parse_question_status(status_text(status)).ok(),
                Some(status)
            );
        }
    }
}
