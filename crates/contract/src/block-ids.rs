use crate::ids::{ApprovalId, BlockId, CommandId, ConversationId, QuestionId, RunId, Seq};

pub fn user_block_id(command_id: CommandId) -> BlockId {
    BlockId(format!("cmd:{command_id}"))
}

pub fn text_block_id(run_id: RunId, index: u32) -> BlockId {
    BlockId(format!("txt:{run_id}:{index}"))
}

pub fn recovered_text_block_id(run_id: RunId) -> BlockId {
    BlockId(format!("txt:{run_id}:recovered"))
}

pub fn reasoning_block_id(run_id: RunId, index: u32) -> BlockId {
    BlockId(format!("rsn:{run_id}:{index}"))
}

pub fn tool_block_id(run_id: RunId, tool_id: &str) -> BlockId {
    BlockId(format!("tool:{run_id}:{tool_id}"))
}

pub fn question_block_id(question_id: QuestionId) -> BlockId {
    BlockId(format!("qst:{question_id}"))
}

pub fn approval_block_id(approval_id: ApprovalId) -> BlockId {
    BlockId(format!("apr:{approval_id}"))
}

pub fn compaction_block_id(run_id: RunId, index: u32) -> BlockId {
    BlockId(format!("cmp:{run_id}:{index}"))
}

pub fn run_status_block_id(run_id: RunId) -> BlockId {
    BlockId(format!("run:{run_id}"))
}

pub fn notice_block_id(run_id: RunId, index: u32) -> BlockId {
    BlockId(format!("ntc:{run_id}:{index}"))
}

/* seq of the event that wrote it */
pub fn parked_reply_block_id(conversation_id: ConversationId, seq: Seq) -> BlockId {
    BlockId(format!("wake:{conversation_id}:{seq}"))
}
