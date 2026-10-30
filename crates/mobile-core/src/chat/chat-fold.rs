use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::{CommandKind, CommandStatus};
use markhor_contract::event::{Event, EventEnvelope, ResolveAction, RunEndStatus};
use markhor_contract::ids::{BlockId, CommandId};

use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_fold_run::fold_run;

/* ported from apps/web transcript-fold*.ts */
pub fn placed(env: &EventEnvelope, index: &BlockIndex, id: BlockId, kind: BlockKind) -> Block {
    Block {
        block_id: id,
        ordinal: index.next_ordinal(),
        command_id: env.command_id,
        run_id: env.run_id,
        rewound: None,
        kind,
    }
}

pub fn user_block(index: &BlockIndex, command: Option<CommandId>) -> Option<Block> {
    let id = markhor_contract::block::user_block_id(command?);
    let block = index.get(&id.0)?;

    matches!(block.kind, BlockKind::UserText { .. }).then(|| block.clone())
}

fn with_status(index: &BlockIndex, command: Option<CommandId>, next: CommandStatus) -> Vec<Block> {
    let Some(mut block) = user_block(index, command) else {
        return Vec::new();
    };

    match &mut block.kind {
        BlockKind::UserText { status, .. } if *status != next => *status = next,
        _ => return Vec::new(),
    }

    vec![block]
}

fn moved(index: &BlockIndex, command: Option<CommandId>, next: CommandStatus) -> Vec<Block> {
    let Some(mut block) = user_block(index, command) else {
        return Vec::new();
    };

    if let BlockKind::UserText { status, .. } = &mut block.kind {
        *status = next;
    }

    block.ordinal = index.next_ordinal();

    vec![block]
}

fn accepted(env: &EventEnvelope, index: &BlockIndex) -> Vec<Block> {
    let Event::CommandAccepted(command) = &env.event else {
        return Vec::new();
    };
    let receipt = &command.receipt;
    let id = markhor_contract::block::user_block_id(receipt.command_id);

    if receipt.kind == CommandKind::Interrupt || index.get(&id.0).is_some() {
        return Vec::new();
    }

    let status = if receipt.kind == CommandKind::Steer {
        CommandStatus::Steering
    } else {
        CommandStatus::Queued
    };
    let mut block = placed(
        env,
        index,
        id,
        BlockKind::UserText {
            text: command.text.clone(),
            status,
            recovery: None,
            attachments: command.attachments.clone(),
            sent_at: Some(receipt.accepted_at.clone()),
            bookmarked: false,
        },
    );

    block.command_id = Some(receipt.command_id);
    block.run_id = None;

    vec![block]
}

fn edited(env: &EventEnvelope, index: &BlockIndex, text: &str) -> Vec<Block> {
    let Some(mut block) = user_block(index, env.command_id) else {
        return Vec::new();
    };

    if let BlockKind::UserText { text: own, .. } = &mut block.kind {
        text.clone_into(own);
    }

    vec![block]
}

fn ended_status(status: RunEndStatus) -> CommandStatus {
    match status {
        RunEndStatus::Completed => CommandStatus::Completed,
        RunEndStatus::Failed => CommandStatus::Failed,
        RunEndStatus::Interrupted => CommandStatus::Interrupted,
    }
}

fn bookmarked(index: &BlockIndex, id: &BlockId, flag: bool) -> Vec<Block> {
    let Some(mut block) = index.get(&id.0).cloned() else {
        return Vec::new();
    };

    match &mut block.kind {
        BlockKind::UserText { bookmarked, .. } if *bookmarked != flag => *bookmarked = flag,
        _ => return Vec::new(),
    }

    vec![block]
}

pub fn fold_event(env: &EventEnvelope, index: &BlockIndex) -> Vec<Block> {
    let command = env.command_id;

    match &env.event {
        Event::CommandAccepted(_) => accepted(env, index),
        Event::MessageBookmarked {
            block_id,
            bookmarked: flag,
        } => bookmarked(index, block_id, *flag),
        Event::CommandEdited { text } => edited(env, index, text),
        Event::QueueReordered { moves } => moves
            .iter()
            .filter_map(|each| {
                let mut block = user_block(index, Some(each.command_id))?;

                block.ordinal = each.ordinal;

                Some(block)
            })
            .collect(),
        Event::CommandRequeued { .. } => with_status(index, command, CommandStatus::Queued),
        Event::CommandPromoted {} => moved(index, command, CommandStatus::Steering),
        Event::RunSteerDelivered {} => moved(index, command, CommandStatus::Delivered),
        Event::CommandResolved { action } => {
            let next = match action {
                ResolveAction::Cancel => CommandStatus::Cancelled,
                ResolveAction::MarkDone => CommandStatus::Completed,
            };

            with_status(index, command, next)
        }
        Event::RunStarted { .. } => moved(index, command, CommandStatus::Running),
        Event::RunDispatchUnknown { .. } => {
            with_status(index, command, CommandStatus::DispatchUnknown)
        }
        Event::RunEnded { status, .. } => {
            let mut blocks = with_status(index, command, ended_status(*status));

            blocks.extend(fold_run(env, index));
            blocks
        }
        _ => fold_run(env, index),
    }
}

#[cfg(test)]
#[path = "chat-fold-last-tests.rs"]
mod last_tests;
#[cfg(test)]
#[path = "chat-fold-more-tests.rs"]
mod more_tests;
#[cfg(test)]
#[path = "chat-fold-tests.rs"]
mod tests;
