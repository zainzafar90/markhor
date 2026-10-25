macro_rules! block_columns {
    () => {
        "SELECT b.block_id, b.ordinal, b.command_id, b.run_id, b.kind,
    b.text, b.tool_id, b.name, b.input_preview, b.is_error, b.output_preview, b.blob_id,
    b.run_status, b.error, q.status, b.input_blob_id, a.approval_id, a.tool_name, a.summary, a.status,
    b.recovery_outcome, b.recovery_evidence, qs.question_id, qs.questions, qs.status, qs.answers"
    };
}

pub const BLOCK_SELECT: &str = concat!(
    block_columns!(),
    " FROM blocks b LEFT JOIN command_states q ON q.command_id = b.command_id AND b.kind = 'user_text'
    LEFT JOIN approvals a ON b.kind = 'approval' AND a.approval_id = substr(b.block_id, 5)
    LEFT JOIN questions qs ON b.kind = 'question' AND qs.question_id = substr(b.block_id, 5)"
);

/* starts from the queued index, never scans history */
pub const QUEUED_BLOCKS_SQL: &str = concat!(
    block_columns!(),
    " FROM command_states q JOIN blocks b ON b.block_id = 'cmd:' || q.command_id
    LEFT JOIN approvals a ON b.kind = 'approval' AND a.approval_id = substr(b.block_id, 5)
    LEFT JOIN questions qs ON b.kind = 'question' AND qs.question_id = substr(b.block_id, 5)
    WHERE q.conversation_id = ?1 AND q.status = 'queued' AND b.ordinal < ?2
    ORDER BY b.ordinal DESC"
);
