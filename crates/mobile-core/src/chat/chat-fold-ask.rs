use markhor_contract::block::{Block, BlockKind};
use markhor_contract::event::{ApprovalStatus, Event, EventEnvelope};

use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_fold_misc::fold_other;
use crate::chat::chat_fold_run::{once, patched};

pub fn fold_ask(
    env: &EventEnvelope,
    index: &BlockIndex,
    _run: Option<markhor_contract::ids::RunId>,
) -> Vec<Block> {
    use markhor_contract::block::{approval_block_id, question_block_id};

    match &env.event {
        Event::RunApprovalRequested {
            approval_id,
            tool_name,
            summary,
            can_allow_session,
            origin,
        } => once(
            env,
            index,
            &approval_block_id(*approval_id),
            BlockKind::Approval {
                approval_id: *approval_id,
                tool_name: tool_name.clone(),
                summary: summary.clone(),
                status: ApprovalStatus::Pending,
                can_allow_session: *can_allow_session,
                origin: origin.clone(),
            },
        ),
        Event::RunApprovalResolved {
            approval_id,
            status,
        } => patched(index, &approval_block_id(*approval_id), |kind| match kind {
            BlockKind::Approval { status: own, .. } if own != status => {
                *own = *status;
                true
            }
            _ => false,
        }),
        Event::RunQuestionAsked {
            question_id,
            questions,
        } => once(
            env,
            index,
            &question_block_id(*question_id),
            BlockKind::Question {
                question_id: *question_id,
                questions: questions.clone(),
                status: markhor_contract::question::QuestionStatus::Pending,
                answers: Vec::new(),
            },
        ),
        Event::RunQuestionAnswered {
            question_id,
            status,
            answers,
        } => patched(index, &question_block_id(*question_id), |kind| match kind {
            BlockKind::Question {
                status: own,
                answers: held,
                ..
            } if own != status => {
                *own = *status;
                held.clone_from(answers);
                true
            }
            _ => false,
        }),
        _ => fold_other(env, index),
    }
}
