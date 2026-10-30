use std::collections::{HashMap, HashSet};

use markhor_contract::attachment::AttachmentRef;
use markhor_contract::event::Event;
use markhor_contract::transfer_link::MovedBlocks;
use markhor_contract::transfer_manifest::MovedBlock;
use markhor_contract::transfer_steps::BLOCK_PAGE;
use rusqlite::{Connection, params};

use crate::attachment::input::validate_new;
use crate::attachment::row::kind_text;
use crate::conversation::create::chat_event;
use crate::journal::append::append;
use crate::op_error::OpError;
use crate::transfer::blocks_write::insert_moved_blocks;
use crate::transfer::commit_chat::Ctx;
use crate::transfer::ids::{moved_attachment_id, moved_command_id};
use crate::transfer::inbox_blocks::staged_page;
use crate::transfer::target_begin::moved_as_new;
use crate::transfer::validate::validate_block;

pub struct Moved {
    pub total: u64,
    /* source block id to its place in the new chat */
    pub positions: HashMap<String, u64>,
}

fn remapped(ctx: &Ctx<'_>, reference: &AttachmentRef) -> AttachmentRef {
    AttachmentRef {
        attachment_id: moved_attachment_id(ctx.tid, reference.attachment_id),
        ..reference.clone()
    }
}

fn remap_block(ctx: &Ctx<'_>, block: MovedBlock) -> MovedBlock {
    let attachments = block.attachments.as_ref().map(|refs| {
        refs.iter()
            .map(|reference| remapped(ctx, reference))
            .collect()
    });

    MovedBlock {
        attachments,
        ..block
    }
}

/* staged pages become blocks and journal events, in order and without gaps */
pub fn move_blocks(tx: &Connection, ctx: &Ctx<'_>) -> Result<Moved, OpError> {
    let mut positions = HashMap::new();
    let mut after = 0_u64;

    loop {
        let page = staged_page(tx, ctx.tid, after, BLOCK_PAGE)?;

        if page.is_empty() {
            break;
        }

        let first = after + 1;
        let mut blocks = Vec::with_capacity(page.len());

        for (offset, (position, block)) in page.into_iter().enumerate() {
            if position != first + offset as u64 {
                return Err(OpError::invalid("staged blocks have a gap"));
            }

            validate_block(&block)?;
            positions.insert(block.source_block_id.clone(), position);
            blocks.push(remap_block(ctx, block));
        }

        insert_moved_blocks(tx, ctx.chat, first, &blocks)?;
        after = first + blocks.len() as u64 - 1;
        append(
            tx,
            ctx.meta,
            &ctx.at,
            chat_event(
                ctx.chat,
                Event::ConversationBlocksMoved(MovedBlocks { first, blocks }),
            ),
        )?;
    }

    Ok(Moved {
        total: after,
        positions,
    })
}

/* sent files belong to their old command's stand-in; queued ones wait to be claimed */
pub fn insert_attachment_rows(tx: &Connection, ctx: &Ctx<'_>) -> Result<(), OpError> {
    let queued: HashSet<&str> = ctx
        .begin
        .locked
        .queued
        .iter()
        .map(|message| message.command_id.as_str())
        .collect();

    for file in &ctx.begin.locked.attachments {
        let thumbnail = validate_new(&moved_as_new(file))?;
        let reference = &file.reference;
        let waiting = queued.contains(file.source_command.as_str());
        let command =
            (!waiting).then(|| moved_command_id(ctx.tid, &file.source_command).to_string());

        tx.execute(
            "INSERT INTO attachments (attachment_id, conversation_id, name, mime, kind, size, width,
                 height, thumbnail, received, state, command_id, position, as_file, created_at,
                 updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?6, ?10, ?11, NULL, 0, ?12, ?12)",
            params![
                moved_attachment_id(ctx.tid, reference.attachment_id).to_string(),
                ctx.chat.to_string(),
                reference.name,
                reference.mime,
                kind_text(reference.kind),
                i64::try_from(reference.size)
                    .map_err(|_| OpError::invalid("attachment size is out of range"))?,
                reference.width,
                reference.height,
                thumbnail,
                if waiting { "ready" } else { "claimed" },
                command,
                ctx.at,
            ],
        )?;
    }

    Ok(())
}
