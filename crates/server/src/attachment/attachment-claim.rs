use std::collections::HashSet;

use markhor_contract::attachment::{
    AttachmentKind, AttachmentRef, FILE_ONLY_TEXT, IMAGE_ONLY_TEXT, MAX_FILES_PER_MESSAGE,
    MAX_MESSAGE_BYTES, UploadState,
};
use markhor_contract::command::SubmitCommand;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::turn_input::TurnImage;
use rusqlite::Connection;

use crate::attachment::document::{document_kind, read_document};
use crate::attachment::files::AttachmentDir;
use crate::attachment::link::{claim_link, has_link, linked_claimed_by};
use crate::attachment::row::{claim, claimed_by, load};
use crate::attachment::text::{
    MAX_INLINE_BYTES, MAX_INLINE_TOTAL, inline_note, is_text_like, read_text, refused_note,
};
use crate::op_error::OpError;

/* in the accept transaction: all resolve or none */
pub fn claim_attachments(
    tx: &Connection,
    conversation_id: ConversationId,
    body: &SubmitCommand,
) -> Result<Vec<AttachmentRef>, OpError> {
    let ids = &body.attachments;

    if ids.len() > MAX_FILES_PER_MESSAGE {
        return Err(OpError::invalid(format!(
            "a message takes at most {MAX_FILES_PER_MESSAGE} files; nothing was stored"
        )));
    }

    if ids.iter().collect::<HashSet<_>>().len() != ids.len() {
        return Err(OpError::invalid("an attachment is listed twice"));
    }

    let mut refs = Vec::with_capacity(ids.len());
    let mut total = 0;

    for (position, id) in ids.iter().enumerate() {
        let Some(row) = load(tx, *id)? else {
            return Err(OpError::not_found(format!(
                "attachment {id} is gone; add the file again"
            )));
        };
        let name = &row.reference.name;
        let linked = row.conversation_id != conversation_id;

        if linked && !has_link(tx, *id, conversation_id)? {
            return Err(OpError::invalid(format!("{name} belongs to another chat")));
        }

        match row.state {
            UploadState::Uploading => {
                return Err(OpError::invalid(format!("{name} is still uploading")));
            }
            UploadState::Claimed if !linked => {
                return Err(OpError::invalid(format!("{name} was already sent")));
            }
            /* the owner's own send may come first */
            UploadState::Claimed | UploadState::Ready => {}
        }

        total += row.reference.size;

        if total > MAX_MESSAGE_BYTES {
            return Err(OpError::invalid(format!(
                "files in one message are limited to {} MiB; nothing was stored",
                MAX_MESSAGE_BYTES / (1024 * 1024)
            )));
        }

        let as_file = body.images_as_files && row.reference.kind == AttachmentKind::Image;

        let claimed = if linked {
            claim_link(tx, *id, conversation_id, body.command_id, position, as_file)?
        } else {
            claim(tx, *id, body.command_id, position, as_file)?
        };

        if !claimed && linked {
            return Err(OpError::invalid(format!("{name} was already sent")));
        }

        if !claimed {
            return Err(OpError::invalid(format!("{name} changed while sending")));
        }

        refs.push(AttachmentRef {
            as_file,
            ..row.reference
        });
    }

    Ok(refs)
}

#[derive(Debug, Default)]
pub struct TurnFiles {
    pub images: Vec<TurnImage>,
    pub notes: Vec<String>,
    pub all_images: bool,
}

/* InlineText: agent cannot open saved paths */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileDelivery {
    ByPath,
    InlineText,
}

pub fn turn_files(
    conn: &Connection,
    dir: &AttachmentDir,
    command_id: CommandId,
    delivery: FileDelivery,
) -> Result<TurnFiles, OpError> {
    let mut rows = claimed_by(conn, command_id)?;

    rows.extend(linked_claimed_by(conn, command_id)?);
    let mut files = TurnFiles {
        all_images: rows
            .iter()
            .all(|row| row.reference.kind == AttachmentKind::Image),
        ..TurnFiles::default()
    };

    let mut budget = MAX_INLINE_TOTAL;

    for row in rows {
        let image = TurnImage {
            path: dir.stored(row.reference.attachment_id),
            mime: row.reference.mime,
            name: row.reference.name,
        };

        match (row.reference.kind, row.as_file) {
            (AttachmentKind::Image, false) => files.images.push(image),
            (AttachmentKind::Image, true) => files.notes.push(image.path_note()),
            (AttachmentKind::File, _) => files.notes.push(file_note(&image, delivery, &mut budget)),
        }
    }

    Ok(files)
}

fn file_note(file: &TurnImage, delivery: FileDelivery, budget: &mut usize) -> String {
    let by_path = || {
        format!(
            "[Attached file \"{}\" is saved at: {}]",
            file.name,
            file.path.display()
        )
    };

    if delivery == FileDelivery::ByPath {
        return by_path();
    }

    let limit = MAX_INLINE_BYTES.min(*budget);
    let read = if is_text_like(&file.name, &file.mime) {
        read_text(&file.path, limit)
    } else if let Some(kind) = document_kind(&file.name) {
        read_document(&file.path, kind, limit)
    } else {
        return by_path();
    };

    match read {
        Ok(text) => {
            *budget -= text.len();

            inline_note(&file.name, &text)
        }
        Err(error) => {
            tracing::warn!(name = %file.name, %error, "attached text not inlined");

            refused_note(&file.name, &file.path, &error)
        }
    }
}

/* agent-only text; the stored message is unchanged */
pub fn with_files(text: String, files: &TurnFiles) -> String {
    let attached = !files.images.is_empty() || !files.notes.is_empty();
    let body = match (text.trim().is_empty() && attached, files.all_images) {
        (false, _) => text,
        (true, true) => IMAGE_ONLY_TEXT.to_owned(),
        (true, false) => FILE_ONLY_TEXT.to_owned(),
    };

    if files.notes.is_empty() {
        return body;
    }

    format!("{body}\n\n{}", files.notes.join("\n"))
}

#[cfg(test)]
#[path = "attachment-claim-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "attachment-as-file-tests.rs"]
mod as_file_tests;
