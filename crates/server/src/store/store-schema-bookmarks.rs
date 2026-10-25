/* v25; keyed by block id, which survives ordinal moves */
pub const BOOKMARKS_DDL: &str = "
CREATE TABLE message_bookmarks (
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    block_id TEXT NOT NULL,
    bookmarked_at TEXT NOT NULL,
    PRIMARY KEY (conversation_id, block_id)
) WITHOUT ROWID;
CREATE INDEX message_bookmarks_newest ON message_bookmarks (conversation_id, bookmarked_at DESC);
";
