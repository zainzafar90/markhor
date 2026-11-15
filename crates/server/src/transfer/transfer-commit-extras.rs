use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::conversation_marks::{ConversationMarks, Snooze};
use markhor_contract::event::Event;
use markhor_contract::ids::BlockId;
use markhor_contract::todo_list::{TodoItem, TodoSnapshot};
use rusqlite::Connection;

use crate::adapter_select::Adapters;
use crate::command::submit::accept;
use crate::conversation::create::chat_event;
use crate::conversation::marks_row::save_marks;
use crate::journal::append::{append, append_quiet};
use crate::journal::read::journal_head;
use crate::op_error::OpError;
use crate::queue::state::pause_queue;
use crate::timeline::bookmark::store_bookmark;
use crate::todo::record::store_items;
use crate::transfer::commit_blocks::Moved;
use crate::transfer::commit_chat::Ctx;
use crate::transfer::ids::{moved_attachment_id, moved_block_id, moved_command_id};

pub fn move_bookmarks(tx: &Connection, ctx: &Ctx<'_>, moved: &Moved) -> Result<(), OpError> {
    for source in &ctx.begin.locked.bookmarks {
        let Some(position) = moved.positions.get(source) else {
            continue;
        };
        let block = moved_block_id(ctx.chat, *position);

        store_bookmark(tx, ctx.chat, &block, true, &ctx.at)?;
        append_quiet(
            tx,
            ctx.meta,
            &ctx.at,
            ctx.chat,
            Event::MessageBookmarked {
                block_id: BlockId(block),
                bookmarked: true,
            },
        )?;
    }

    Ok(())
}

/* to-do snapshot, pin, snooze; chat starts seen */
pub fn move_marks(tx: &Connection, ctx: &Ctx<'_>) -> Result<(), OpError> {
    let locked = &ctx.begin.locked;

    if !locked.todos.is_empty() {
        let items: Vec<TodoItem> = locked
            .todos
            .iter()
            .map(|item| TodoItem {
                id: None,
                text: item.text.clone(),
                status: item.status,
            })
            .collect();
        let envelope = append(
            tx,
            ctx.meta,
            &ctx.at,
            chat_event(
                ctx.chat,
                Event::RunTodos(TodoSnapshot {
                    items: items.clone(),
                    explanation: None,
                }),
            ),
        )?;

        store_items(tx, ctx.chat, &items, envelope.seq)?;
    }

    let head = journal_head(tx)?;
    let marks = ConversationMarks {
        seen_seq: head,
        pinned: locked.pinned,
        snooze: locked.snooze.as_ref().map(|snooze| Snooze {
            after_seq: head,
            until: snooze.until.clone(),
        }),
        auto_resume: false,
        keep_on_deck: false,
        order: None,
    };

    if !locked.pinned && locked.snooze.is_none() {
        return Ok(());
    }

    save_marks(tx, ctx.chat, &marks)?;
    append_quiet(
        tx,
        ctx.meta,
        &ctx.at,
        ctx.chat,
        Event::ConversationMarked(marks),
    )?;

    Ok(())
}

/* arrive ordered and paused; none runs unseen */
pub fn move_queue(
    tx: &rusqlite::Transaction<'_>,
    ctx: &Ctx<'_>,
    adapters: &Adapters,
) -> Result<(), OpError> {
    let queued = &ctx.begin.locked.queued;

    if queued.is_empty() {
        return Ok(());
    }

    let reason = format!("moved from {}", ctx.begin.source_name);

    pause_queue(tx, ctx.meta, &ctx.at, ctx.chat, &reason)?;

    for message in queued {
        let body = SubmitCommand {
            command_id: moved_command_id(ctx.tid, &message.command_id),
            kind: CommandKind::QueueNext,
            text: message.text.clone(),
            settings: CommandSettings {
                model: message.model.clone(),
            },
            expected_run_id: None,
            expected_environment_id: None,
            attachments: message
                .attachments
                .iter()
                .map(|file| moved_attachment_id(ctx.tid, file.attachment_id))
                .collect(),
            images_as_files: message.images_as_files,
            skip_idle_compaction: false,
            retry_of: None,
        };

        accept(tx, ctx.meta, adapters, ctx.chat, &body)?;
    }

    Ok(())
}
