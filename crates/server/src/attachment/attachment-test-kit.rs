use markhor_contract::attachment::{AttachmentKind, NewAttachment};
use markhor_contract::ids::{AttachmentId, ConversationId};
use rusqlite::{Connection, params};

use crate::attachment::row::{insert_new, mark_ready};

pub fn chat(conn: &Connection, id: ConversationId) {
    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, last_activity_at, harness)
         VALUES (?1, 'chat', '/tmp', 'default', ?1, 'now', 'fake')",
        params![id.to_string()],
    )
    .unwrap();
}

pub fn ready_file(conn: &Connection, owner: ConversationId) -> AttachmentId {
    let id = AttachmentId::new_v7();
    let body = NewAttachment {
        attachment_id: id,
        name: "shot.png".to_owned(),
        mime: "image/png".to_owned(),
        kind: AttachmentKind::Image,
        size: 4,
        width: None,
        height: None,
        thumbnail: None,
    };

    insert_new(conn, owner, &body, None).unwrap();
    conn.execute(
        "UPDATE attachments SET received = size WHERE attachment_id = ?1",
        params![id.to_string()],
    )
    .unwrap();
    mark_ready(conn, id, "image/png").unwrap();

    id
}
