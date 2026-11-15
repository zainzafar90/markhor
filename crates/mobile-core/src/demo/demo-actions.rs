use markhor_contract::block::{BlockKind, ConversationStatus};
use markhor_contract::command::{CommandKind, SubmitCommand};
use markhor_contract::conversation_marks::{MarkChange, MarksReply, Snooze};
use markhor_contract::conversation_outcome::LastRunOutcome;
use markhor_contract::event::{ApprovalStatus, RunEndStatus};
use markhor_contract::ids::ConversationId;
use markhor_contract::question::{
    QuestionAction, QuestionAnswerBody, QuestionReply, QuestionStatus,
};
use markhor_contract::reply::{AcceptedReply, ErrorCode};
use markhor_contract::write::{ApprovalReply, Decision};

use crate::demo::demo_fixtures::{self as fx, load};
use crate::demo::demo_state::DemoState;
use crate::ffi::ffi_records::AskKind;
use crate::session::session_clock::now_ms;

pub type Rejection = (ErrorCode, &'static str);

fn stopped(state: &mut DemoState, id: ConversationId) -> Result<(), Rejection> {
    let chat = state
        .chat_mut(id)
        .map_err(|_| (ErrorCode::NotFound, "no such chat"))?;

    chat.status = ConversationStatus::Idle;
    chat.attention = None;
    chat.pending_ask = None;
    chat.output_seq += 1;
    chat.last_activity_at = crate::demo::demo_ids::at(now_ms(), 0).unwrap_or_default();
    chat.last_run_outcome = Some(LastRunOutcome {
        status: RunEndStatus::Interrupted,
        reason: None,
    });

    Ok(())
}

fn resumed(state: &mut DemoState, id: ConversationId) -> Result<(), Rejection> {
    let chat = state
        .chat_mut(id)
        .map_err(|_| (ErrorCode::NotFound, "no such chat"))?;

    chat.status = ConversationStatus::Running;
    chat.attention = None;
    chat.pending_ask = None;

    Ok(())
}

pub fn decide(
    state: &mut DemoState,
    approval: &str,
    decision: Decision,
) -> Result<ApprovalReply, Rejection> {
    let chat = state
        .chat_asking(AskKind::Approval, approval)
        .ok_or((ErrorCode::ApprovalResolved, "already decided"))?;
    let status = match decision {
        Decision::Allow | Decision::AllowSession => ApprovalStatus::Allowed,
        Decision::Deny => ApprovalStatus::Denied,
    };
    let page = state
        .pages
        .get_mut(&chat)
        .ok_or((ErrorCode::NotFound, "no page"))?;
    let mut approval_id = None;

    for block in &mut page.blocks {
        if let BlockKind::Approval {
            approval_id: own,
            status: own_status,
            ..
        } = &mut block.kind
        {
            *own_status = status;
            approval_id = Some(*own);
        }
    }

    match decision {
        Decision::Allow | Decision::AllowSession => resumed(state, chat)?,
        Decision::Deny => stopped(state, chat)?,
    }

    let approval_id = approval_id.ok_or((ErrorCode::NotFound, "no approval"))?;

    Ok(ApprovalReply {
        environment_id: state.environment_id,
        approval_id,
        status,
    })
}

pub fn answer(
    state: &mut DemoState,
    question: &str,
    body: &QuestionAnswerBody,
) -> Result<QuestionReply, Rejection> {
    let chat = state
        .chat_asking(AskKind::Question, question)
        .ok_or((ErrorCode::QuestionAnswered, "already answered"))?;
    let answered = body.action == QuestionAction::Answer;
    let status = if answered {
        QuestionStatus::Answered
    } else {
        QuestionStatus::Skipped
    };
    let page = state
        .pages
        .get_mut(&chat)
        .ok_or((ErrorCode::NotFound, "no page"))?;
    let mut question_id = None;

    for block in &mut page.blocks {
        if let BlockKind::Question {
            question_id: own,
            status: own_status,
            ..
        } = &mut block.kind
        {
            *own_status = status;
            question_id = Some(*own);
        }
    }

    if answered {
        resumed(state, chat)?
    } else {
        stopped(state, chat)?
    }

    let question_id = question_id.ok_or((ErrorCode::NotFound, "no question"))?;

    Ok(QuestionReply {
        environment_id: state.environment_id,
        question_id,
        status,
    })
}

pub fn interrupt(
    state: &mut DemoState,
    chat: ConversationId,
    command: &SubmitCommand,
) -> Result<AcceptedReply, Rejection> {
    let page = state
        .pages
        .get_mut(&chat)
        .ok_or((ErrorCode::NotFound, "no page"))?;
    let active = page
        .active_run
        .take()
        .ok_or((ErrorCode::RunMismatch, "nothing is running"))?;

    if command.kind != CommandKind::Interrupt || command.expected_run_id != Some(active.run_id) {
        return Err((ErrorCode::RunMismatch, "that run is over"));
    }

    stopped(state, chat)?;

    let mut accepted: AcceptedReply =
        load("accepted", fx::ACCEPTED).map_err(|_| (ErrorCode::Invalid, "fixture"))?;

    accepted.receipt.command_id = command.command_id;
    accepted.receipt.conversation_id = chat;
    accepted.receipt.kind = CommandKind::Interrupt;

    Ok(accepted)
}

pub fn mark(
    state: &mut DemoState,
    chat: ConversationId,
    change: &MarkChange,
) -> Result<MarksReply, Rejection> {
    let environment_id = state.environment_id;
    let chat = state
        .chat_mut(chat)
        .map_err(|_| (ErrorCode::NotFound, "no such chat"))?;

    match change {
        MarkChange::Seen { seq } => chat.marks.seen_seq = chat.marks.seen_seq.max(*seq),
        MarkChange::Pin { pinned } => chat.marks.pinned = *pinned,
        MarkChange::Snooze { until } => {
            chat.marks.snooze = Some(Snooze {
                after_seq: chat.output_seq,
                until: until.clone(),
            });
        }
        MarkChange::Wake {} => chat.marks.snooze = None,
        MarkChange::AutoResume { auto_resume } => chat.marks.auto_resume = *auto_resume,
        MarkChange::KeepOnDeck { keep_on_deck } => chat.marks.keep_on_deck = *keep_on_deck,
        MarkChange::Move { .. } => {}
    }

    Ok(MarksReply {
        environment_id,
        replayed: false,
        conversation_id: chat.conversation_id,
        marks: chat.marks.clone(),
    })
}
