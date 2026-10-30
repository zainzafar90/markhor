use base64ct::{Base64, Encoding};
use markhor_contract::attachment::{
    AttachmentKind, MAX_FILE_BYTES, MAX_IMAGE_BYTES, MAX_NAME_CHARS, MAX_THUMBNAIL_BYTES,
    NewAttachment,
};
use markhor_contract::ids::ConversationId;
use markhor_contract::turn_input::IMAGE_MIMES;

use crate::attachment::row::AttachmentRow;
use crate::attachment::sniff::sniff_thumbnail;
use crate::op_error::OpError;

const MAX_MIME_CHARS: usize = 100;
const MAX_SIDE: u32 = 100_000;

pub fn same_file(
    row: AttachmentRow,
    conversation_id: ConversationId,
    body: &NewAttachment,
) -> Result<AttachmentRow, OpError> {
    let reference = &row.reference;
    let same = row.conversation_id == conversation_id
        && reference.name == body.name
        && reference.size == body.size
        && reference.kind == body.kind;

    if !same {
        return Err(OpError::invalid(
            "attachment_id already names a different file; nothing was stored",
        ));
    }

    Ok(row)
}

/* checked again here; the client may be modified */
pub fn validate_new(body: &NewAttachment) -> Result<Option<Vec<u8>>, OpError> {
    valid_name(&body.name)?;
    valid_mime(&body.mime)?;

    let limit = match body.kind {
        AttachmentKind::Image => MAX_IMAGE_BYTES,
        AttachmentKind::File => MAX_FILE_BYTES,
    };

    if body.size == 0 {
        return Err(OpError::invalid(format!("{} is empty", body.name)));
    }

    if body.size > limit {
        return Err(OpError::invalid(format!(
            "{} is {} MiB; the limit is {} MiB",
            body.name,
            body.size.div_ceil(1024 * 1024),
            limit / (1024 * 1024)
        )));
    }

    if body.kind == AttachmentKind::Image && !IMAGE_MIMES.contains(&body.mime.as_str()) {
        return Err(OpError::invalid(format!(
            "{} is {}; images must be PNG, JPEG, GIF or WebP",
            body.name, body.mime
        )));
    }

    let too_big = |side: Option<u32>| side.is_some_and(|side| side == 0 || side > MAX_SIDE);

    if too_big(body.width) || too_big(body.height) {
        return Err(OpError::invalid("image dimensions are out of range"));
    }

    body.thumbnail.as_deref().map(thumbnail_bytes).transpose()
}

fn valid_name(name: &str) -> Result<(), OpError> {
    let length = name.chars().count();

    if length == 0 || length > MAX_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(OpError::invalid(format!(
            "file name must be 1 to {MAX_NAME_CHARS} characters with no control characters"
        )));
    }

    Ok(())
}

fn valid_mime(mime: &str) -> Result<(), OpError> {
    let token = |c: char| c.is_ascii_alphanumeric() || "/+.-_;=".contains(c);

    if mime.is_empty() || mime.len() > MAX_MIME_CHARS || !mime.chars().all(token) {
        return Err(OpError::invalid("mime type is not valid"));
    }

    Ok(())
}

fn thumbnail_bytes(encoded: &str) -> Result<Vec<u8>, OpError> {
    let bytes = Base64::decode_vec(encoded)
        .map_err(|_| OpError::invalid("thumbnail is not valid base64"))?;

    if bytes.len() > MAX_THUMBNAIL_BYTES {
        return Err(OpError::invalid(format!(
            "thumbnail is {} KiB; the limit is {} KiB",
            bytes.len().div_ceil(1024),
            MAX_THUMBNAIL_BYTES / 1024
        )));
    }

    if sniff_thumbnail(&bytes).is_none() {
        return Err(OpError::invalid("thumbnail must be JPEG, PNG or WebP"));
    }

    Ok(bytes)
}

#[cfg(test)]
#[path = "attachment-input-tests.rs"]
mod tests;
