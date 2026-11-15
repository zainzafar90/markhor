use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::ids::BlockId;
use markhor_contract::rewind::REWIND_INTERRUPTED_TEXT;
use markhor_contract::session_import::ImportedRole;
use uuid::Uuid;

use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_fold::user_block;
use crate::chat::chat_fold_run::once;

fn rewound(index: &BlockIndex, id: Uuid, from: u64) -> Vec<Block> {
    index
        .ordered_from(from)
        .filter(|block| block.rewound.is_none())
        .filter(|block| {
            !matches!(
                &block.kind,
                BlockKind::UserText {
                    status: CommandStatus::Queued,
                    ..
                }
            )
        })
        .map(|block| Block {
            rewound: Some(id),
            ..block.clone()
        })
        .collect()
}

fn undone(index: &BlockIndex, id: Uuid) -> Vec<Block> {
    index
        .rewound_by(id)
        .into_iter()
        .map(|block| Block {
            rewound: None,
            ..block
        })
        .collect()
}

pub fn fold_other(env: &EventEnvelope, index: &BlockIndex) -> Vec<Block> {
    match &env.event {
        Event::RunCompacted(done) => once(
            env,
            index,
            &done.block_id,
            BlockKind::Compaction {
                before_tokens: done.compaction.before_tokens,
                after_tokens: done.compaction.after_tokens,
                trigger: done.trigger,
            },
        ),
        Event::RunReconciled { outcome, evidence } => {
            let Some(mut block) = user_block(index, env.command_id) else {
                return Vec::new();
            };

            if let BlockKind::UserText { recovery, .. } = &mut block.kind {
                *recovery = Some(markhor_contract::reconcile::RecoveryNote {
                    outcome: *outcome,
                    evidence: evidence.clone(),
                });
            }

            vec![block]
        }
        Event::RunHandoff(handoff) => {
            let kind = BlockKind::AgentSwitch {
                facts: handoff.facts.clone(),
            };
            let mut blocks = once(env, index, &handoff.block_id, kind);

            blocks.iter_mut().for_each(|block| block.run_id = None);
            blocks
        }
        Event::ConversationFolderChanged(change) => {
            let id = BlockId(format!("folder:{}", env.seq));
            let text = format!("Moved from {} to {}", change.previous_cwd, change.cwd);
            let mut blocks = once(env, index, &id, BlockKind::Notice { text });

            blocks.iter_mut().for_each(|block| {
                block.command_id = None;
                block.run_id = None;
            });
            blocks
        }
        Event::ConversationMessageImported(item) => {
            let kind = match item.role {
                ImportedRole::User => BlockKind::UserText {
                    text: item.text.clone(),
                    status: CommandStatus::Completed,
                    recovery: None,
                    attachments: Vec::new(),
                    sent_at: None,
                    bookmarked: false,
                    ran_by: None,
                },
                ImportedRole::Assistant => BlockKind::AssistantText {
                    text: item.text.clone(),
                },
            };
            let mut blocks = once(env, index, &item.block_id, kind);

            blocks.iter_mut().for_each(|block| {
                block.command_id = None;
                block.run_id = None;
            });
            blocks
        }
        Event::ConversationRewound(done) => rewound(index, done.rewind_id, done.from_ordinal),
        Event::ConversationRewindUndone { rewind_id } => undone(index, *rewind_id),
        Event::ConversationRewindInterrupted { .. } => {
            let id = BlockId(format!("rewind-interrupted:{}", env.seq));
            let text = REWIND_INTERRUPTED_TEXT.to_owned();
            let mut blocks = once(env, index, &id, BlockKind::Notice { text });

            blocks.iter_mut().for_each(|block| {
                block.command_id = None;
                block.run_id = None;
            });
            blocks
        }
        Event::ConversationParkedReply { block_id, text } => once(
            env,
            index,
            block_id,
            BlockKind::AssistantText { text: text.clone() },
        ),
        Event::ConversationParkedTool { block_id, text } => once(
            env,
            index,
            block_id,
            BlockKind::Notice { text: text.clone() },
        ),
        _ => Vec::new(),
    }
}
