/* v18; one stash per environment, every device */
pub const STASH_DDL: &str = "
CREATE TABLE draft_stash (
    position INTEGER PRIMARY KEY,
    stash_id TEXT NOT NULL UNIQUE,
    text TEXT NOT NULL CHECK (text <> '' AND length(CAST(text AS BLOB)) <= 1048576),
    saved_at TEXT NOT NULL
);
";

/* v23; branch builds created it at runtime */
pub const STASH_RESTORES_DDL: &str = "
CREATE TABLE IF NOT EXISTS draft_stash_restores (
    stash_id TEXT PRIMARY KEY,
    request_id TEXT NOT NULL UNIQUE,
    text TEXT NOT NULL
);
DELETE FROM draft_stash_restores WHERE text IS NULL;
";
