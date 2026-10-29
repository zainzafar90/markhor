use zenro_contract::block::{Block, BlockKind, BlockPage};
use zenro_contract::event::ApprovalStatus;
use zenro_contract::ids::{ApprovalId, BlockId, QuestionId};
use zenro_contract::question::QuestionStatus;
use zenro_contract::todo_list::{TodoListReply, TodoStatus};
use zenro_contract::turn_diff::TurnList;

use crate::demo::demo_fixtures::{self as fx, load};
use crate::demo::demo_ids::{conversation, id};
use crate::demo::demo_state::DemoState;
use crate::ffi::ffi_error::CoreError;

/* the approval at the server's cut: 4096 bytes */
pub const CAP_BYTES: usize = 4096;

fn long_command() -> String {
    let mut text = String::from("pnpm install --frozen-lockfile");

    while text.len() < CAP_BYTES {
        let next = format!(" && echo step-{}", text.len());

        text.push_str(&next[..next.len().min(CAP_BYTES - text.len())]);
    }

    text
}

fn approval_block(base: &Block, n: u16, summary: String) -> Result<Block, CoreError> {
    let approval_id = ApprovalId(id('d', n)?);
    let mut block = base.clone();

    block.block_id = BlockId(format!("apr:{approval_id}"));
    block.kind = BlockKind::Approval {
        approval_id,
        tool_name: "Bash".to_owned(),
        summary,
        status: ApprovalStatus::Pending,
    };

    Ok(block)
}

fn question_block(base: &Block, question_id: QuestionId) -> Block {
    let mut block = base.clone();

    block.block_id = BlockId(format!("qst:{question_id}"));

    if let BlockKind::Question {
        question_id: own,
        status,
        ..
    } = &mut block.kind
    {
        *own = question_id;
        *status = QuestionStatus::Pending;
    }

    block
}

pub fn fill_pages(state: &mut DemoState) -> Result<(), CoreError> {
    let active: BlockPage = load("active page", fx::PAGE_ACTIVE)?;
    let done: BlockPage = load("done page", fx::PAGE_DONE)?;
    let approval: Block = load("approval", fx::APPROVAL)?;
    let question: Block = load("question", fx::QUESTION)?;
    let summaries = [
        (1, "touch zenro-approval-test".to_owned()),
        (2, long_command()),
    ];

    for (n, summary) in summaries {
        let mut page = active.clone();

        page.blocks
            .insert(0, approval_block(&approval, n, summary)?);
        state.pages.insert(conversation(n)?, page);
    }

    let mut asking = active.clone();

    asking
        .blocks
        .insert(0, question_block(&question, QuestionId(id('f', 1)?)));
    state.pages.insert(conversation(3)?, asking);
    state.pages.insert(conversation(4)?, active);

    for n in 5..=7 {
        state.pages.insert(conversation(n)?, done.clone());
    }

    Ok(())
}

/* a plan of four steps with two done, and a saved diff */
pub fn fill_progress(state: &mut DemoState) -> Result<(), CoreError> {
    let todos: TodoListReply = load("todos", fx::TODOS)?;
    let mut items = todos.items;
    let template = items
        .last()
        .cloned()
        .ok_or_else(|| CoreError::internal("demo todos"))?;

    items.extend([template.clone(), template.clone(), template]);
    for (item, status) in items.iter_mut().zip([
        TodoStatus::Completed,
        TodoStatus::Completed,
        TodoStatus::InProgress,
        TodoStatus::Pending,
    ]) {
        item.status = status;
    }
    items.truncate(4);
    state.todos.insert(conversation(4)?, items);

    let mut turns: TurnList = load("turns", fx::TURNS)?;

    turns.turns.truncate(1);
    state.turns.insert(conversation(6)?, turns.turns);

    Ok(())
}
