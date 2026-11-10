use markhor_contract::block::Block;
use rusqlite::{Connection, Params};

use crate::history::block_row::{into_read_block, read_raw};
use crate::op_error::OpError;

macro_rules! block_columns {
    () => {
        "SELECT b.block_id, b.ordinal, b.command_id, b.run_id, b.kind,
    b.text, b.tool_id, b.name, b.input_preview, b.is_error, b.output_preview, b.blob_id,
    b.run_status, b.error, q.status, b.input_blob_id, a.approval_id, a.tool_name, a.summary, a.status,
    b.recovery_outcome, b.recovery_evidence, qs.question_id, qs.questions, qs.status, qs.answers,
    json_extract(cj.envelope, '$.data.before_tokens'), json_extract(cj.envelope, '$.data.after_tokens'),
    b.end_reason, b.attachments, r.accepted_at,
    (b.kind = 'user_text' AND EXISTS (SELECT 1 FROM message_bookmarks m
        WHERE m.conversation_id = b.conversation_id AND m.block_id = b.block_id)),
    b.rewind_id, a.can_allow_session, b.tool_facts, d.account_id,
    json_extract(sj.envelope, '$.at'), json_extract(ej.envelope, '$.at'),
    (SELECT json_object('harness', COALESCE(rd.harness, r.harness), 'acp_agent', rd.acp_agent)
        FROM run_dispatches rd WHERE b.kind = 'user_text' AND rd.command_id = b.command_id
            AND COALESCE(rd.harness, r.harness) IS NOT NULL
        ORDER BY rd.rowid DESC LIMIT 1)"
    };
}

/* compaction counts live in their journal event */
macro_rules! side_joins {
    () => {
        "
    LEFT JOIN receipts r ON b.kind = 'user_text' AND r.command_id = b.command_id
    LEFT JOIN run_dispatches d ON b.kind = 'run_status' AND d.run_id = b.run_id
    LEFT JOIN journal sj ON b.kind = 'run_status' AND sj.type = 'run.started' AND sj.run_id = b.run_id
    LEFT JOIN journal ej ON b.kind = 'run_status' AND ej.type = 'run.ended' AND ej.run_id = b.run_id
    LEFT JOIN approvals a ON b.kind = 'approval' AND a.approval_id = substr(b.block_id, 5)
    LEFT JOIN questions qs ON b.kind = 'question' AND qs.question_id = substr(b.block_id, 5)
    LEFT JOIN journal cj ON b.kind = 'compaction' AND cj.type = 'run.compacted'
        AND cj.run_id = b.run_id AND json_extract(cj.envelope, '$.data.block_id') = b.block_id"
    };
}

pub const BLOCK_SELECT: &str = concat!(
    block_columns!(),
    " FROM blocks b LEFT JOIN command_states q ON q.command_id = b.command_id AND b.kind = 'user_text'",
    side_joins!()
);

/* starts from the queued index, never scans history */
pub const QUEUED_BLOCKS_SQL: &str = concat!(
    block_columns!(),
    " FROM command_states q JOIN blocks b ON b.block_id = 'cmd:' || q.command_id",
    side_joins!(),
    "
    WHERE q.conversation_id = ?1 AND q.status = 'queued' AND b.ordinal < ?2
    ORDER BY b.ordinal DESC"
);

/* fixed text only; values go in params */
pub fn read_blocks(
    conn: &Connection,
    filter: &str,
    params: impl Params,
) -> Result<Vec<Block>, OpError> {
    let mut statement = conn.prepare_cached(&format!("{BLOCK_SELECT} {filter}"))?;
    let rows = statement.query_map(params, read_raw)?;
    let mut blocks = Vec::new();

    for raw in rows {
        blocks.push(into_read_block(conn, raw?)?);
    }

    Ok(blocks)
}
