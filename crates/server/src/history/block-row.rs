use rusqlite::Row;
use zenro_contract::block::{Block, BlockKind};
use zenro_contract::command::CommandStatus;
use zenro_contract::event::RunEndStatus;
use zenro_contract::ids::{ApprovalId, BlobId, BlockId, CommandId, RunId};
use zenro_contract::reconcile::RecoveryNote;
use zenro_contract::run_end::EndReason;

use crate::approval::status::parse_approval_status;
use crate::command::receipt::parse_uuid;
use crate::command::status::parse_status;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::question::row::question_kind;

pub struct RawBlock {
    block_id: String,
    ordinal: i64,
    command_id: Option<String>,
    run_id: Option<String>,
    kind: String,
    text: Option<String>,
    tool_id: Option<String>,
    name: Option<String>,
    input_preview: Option<String>,
    is_error: Option<bool>,
    output_preview: Option<String>,
    blob_id: Option<String>,
    run_status: Option<String>,
    error: Option<String>,
    command_status: Option<String>,
    input_blob_id: Option<String>,
    approval_id: Option<String>,
    tool_name: Option<String>,
    summary: Option<String>,
    approval_status: Option<String>,
    recovery_outcome: Option<String>,
    recovery_evidence: Option<String>,
    question_id: Option<String>,
    questions: Option<String>,
    question_status: Option<String>,
    answers: Option<String>,
    before_tokens: Option<i64>,
    after_tokens: Option<i64>,
    end_reason: Option<String>,
    attachments: Option<String>,
}

pub fn read_raw(row: &Row<'_>) -> rusqlite::Result<RawBlock> {
    Ok(RawBlock {
        block_id: row.get(0)?,
        ordinal: row.get(1)?,
        command_id: row.get(2)?,
        run_id: row.get(3)?,
        kind: row.get(4)?,
        text: row.get(5)?,
        tool_id: row.get(6)?,
        name: row.get(7)?,
        input_preview: row.get(8)?,
        is_error: row.get(9)?,
        output_preview: row.get(10)?,
        blob_id: row.get(11)?,
        run_status: row.get(12)?,
        error: row.get(13)?,
        command_status: row.get(14)?,
        input_blob_id: row.get(15)?,
        approval_id: row.get(16)?,
        tool_name: row.get(17)?,
        summary: row.get(18)?,
        approval_status: row.get(19)?,
        recovery_outcome: row.get(20)?,
        recovery_evidence: row.get(21)?,
        question_id: row.get(22)?,
        questions: row.get(23)?,
        question_status: row.get(24)?,
        answers: row.get(25)?,
        before_tokens: row.get(26)?,
        after_tokens: row.get(27)?,
        end_reason: row.get(28)?,
        attachments: row.get(29)?,
    })
}

pub fn into_block(raw: RawBlock) -> Result<Block, OpError> {
    let kind = match raw.kind.as_str() {
        "user_text" => BlockKind::UserText {
            text: required(raw.text, &raw.block_id)?,
            status: user_status(raw.command_id.as_deref(), raw.command_status, &raw.block_id)?,
            recovery: recovery_note(raw.recovery_outcome, raw.recovery_evidence, &raw.block_id)?,
            attachments: match raw.attachments {
                Some(json) => serde_json::from_str(&json)?,
                None => Vec::new(),
            },
        },
        "assistant_text" => BlockKind::AssistantText {
            text: required(raw.text, &raw.block_id)?,
        },
        "reasoning" => BlockKind::Reasoning {
            text: required(raw.text, &raw.block_id)?,
        },
        "tool" => BlockKind::Tool {
            tool_id: required(raw.tool_id, &raw.block_id)?,
            name: required(raw.name, &raw.block_id)?,
            input_preview: required(raw.input_preview, &raw.block_id)?,
            input_blob_id: raw.input_blob_id.map(BlobId),
            is_error: raw.is_error,
            output_preview: raw.output_preview,
            blob_id: raw.blob_id.map(BlobId),
        },
        "run_status" => BlockKind::RunStatus {
            status: parse_stored::<RunEndStatus>(&required(raw.run_status, &raw.block_id)?)?,
            error: raw.error,
            reason: raw
                .end_reason
                .as_deref()
                .map(parse_stored::<EndReason>)
                .transpose()?,
        },
        "notice" => BlockKind::Notice {
            text: required(raw.text, &raw.block_id)?,
        },
        "approval" => BlockKind::Approval {
            approval_id: ApprovalId(parse_uuid(&required(raw.approval_id, &raw.block_id)?)?),
            tool_name: required(raw.tool_name, &raw.block_id)?,
            summary: required(raw.summary, &raw.block_id)?,
            status: parse_approval_status(&required(raw.approval_status, &raw.block_id)?)?,
        },
        "question" => question_kind(
            raw.question_id,
            raw.questions,
            raw.question_status,
            raw.answers,
        )?,
        "compaction" => BlockKind::Compaction {
            before_tokens: raw.before_tokens.map(to_u64).transpose()?,
            after_tokens: raw.after_tokens.map(to_u64).transpose()?,
        },
        other => {
            return Err(OpError::Persistence(format!(
                "unknown stored block kind {other}"
            )));
        }
    };

    Ok(Block {
        block_id: BlockId(raw.block_id),
        ordinal: to_u64(raw.ordinal)?,
        command_id: raw
            .command_id
            .as_deref()
            .map(parse_uuid)
            .transpose()?
            .map(CommandId),
        run_id: raw
            .run_id
            .as_deref()
            .map(parse_uuid)
            .transpose()?
            .map(RunId),
        kind,
    })
}

fn required(value: Option<String>, block_id: &str) -> Result<String, OpError> {
    value.ok_or_else(|| OpError::Persistence(format!("block {block_id} is missing a field")))
}

/* a stored snake_case enum: run status or end reason */
fn parse_stored<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown stored run value {text}")))
}

fn recovery_note(
    outcome: Option<String>,
    evidence: Option<String>,
    block_id: &str,
) -> Result<Option<RecoveryNote>, OpError> {
    match (outcome, evidence) {
        (None, None) => Ok(None),
        (Some(outcome), Some(evidence)) => Ok(Some(RecoveryNote {
            outcome: serde_json::from_value(serde_json::Value::String(outcome)).map_err(|_| {
                OpError::Persistence(format!("block {block_id} has an unknown recovery outcome"))
            })?,
            evidence,
        })),
        _ => Err(OpError::Persistence(format!(
            "block {block_id} has half a recovery note"
        ))),
    }
}

/* imported messages have no command; they were sent */
fn user_status(
    command: Option<&str>,
    status: Option<String>,
    id: &str,
) -> Result<CommandStatus, OpError> {
    match (command, status) {
        (None, None) => Ok(CommandStatus::Completed),
        (_, status) => parse_status(&required(status, id)?),
    }
}
