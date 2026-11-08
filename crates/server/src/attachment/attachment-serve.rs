use markhor_contract::attachment::{AttachmentKind, AttachmentRef, UploadState};
use markhor_contract::ids::AttachmentId;

use rusqlite::{Connection, OptionalExtension, params};

use crate::attachment::files::blocking;
use crate::attachment::row::load;
use crate::attachment::upload::Uploads;
use crate::op_error::OpError;

pub enum Content {
    Bytes(Vec<u8>),
    File(std::fs::File, u64),
}

pub struct Served {
    pub content: Content,
    pub content_type: String,
    pub disposition: String,
}

/* images by their sniffed type; files never render */
pub async fn stored_file(uploads: &Uploads, id: AttachmentId) -> Result<Served, OpError> {
    let row = uploads.store.read(move |conn| load(conn, id)).await?;
    let Some(row) = row.filter(|row| row.state != UploadState::Uploading) else {
        return Err(OpError::not_found(
            "attachment not found or not uploaded yet",
        ));
    };
    let dir = uploads.dir.clone();
    let (file, len) = blocking(move || dir.open_stored(id)).await?;

    Ok(Served {
        content: Content::File(file, len),
        content_type: content_type(&row.reference).to_owned(),
        disposition: disposition(&row.reference),
    })
}

pub async fn stored_thumbnail(uploads: &Uploads, id: AttachmentId) -> Result<Served, OpError> {
    let bytes = uploads.store.read(move |conn| thumbnail(conn, id)).await?;
    let Some(bytes) = bytes else {
        return Err(OpError::not_found("attachment has no thumbnail"));
    };
    let content_type = crate::attachment::sniff::sniff_thumbnail(&bytes)
        .ok_or_else(|| OpError::Persistence("stored thumbnail is not an image".to_owned()))?;

    Ok(Served {
        content: Content::Bytes(bytes),
        content_type: content_type.to_owned(),
        disposition: "inline".to_owned(),
    })
}

pub fn thumbnail(conn: &Connection, id: AttachmentId) -> Result<Option<Vec<u8>>, OpError> {
    let bytes = conn
        .query_row(
            "SELECT thumbnail FROM attachments WHERE attachment_id = ?1",
            params![id.to_string()],
            |row| row.get::<_, Option<Vec<u8>>>(0),
        )
        .optional()?;

    Ok(bytes.flatten())
}

fn content_type(reference: &AttachmentRef) -> &str {
    match reference.kind {
        AttachmentKind::Image => &reference.mime,
        AttachmentKind::File => "application/octet-stream",
    }
}

fn disposition(reference: &AttachmentRef) -> String {
    let mode = match reference.kind {
        AttachmentKind::Image => "inline",
        AttachmentKind::File => "attachment",
    };

    format!("{mode}; filename=\"{}\"", ascii_name(&reference.name))
}

/* header-safe: no quotes, no control characters */
fn ascii_name(name: &str) -> String {
    name.chars()
        .map(|c| match c.is_ascii_alphanumeric() || "._- ".contains(c) {
            true => c,
            false => '_',
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::ascii_name;

    #[test]
    fn a_hostile_file_name_cannot_break_out_of_the_header() {
        assert_eq!(ascii_name("a\"b\r\nc.txt"), "a_b__c.txt");
        assert_eq!(ascii_name("résumé.pdf"), "r_sum_.pdf");
    }
}
