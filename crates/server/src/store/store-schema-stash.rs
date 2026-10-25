/* v18; one stash per environment, every device */
pub const STASH_DDL: &str = "
CREATE TABLE draft_stash (
    position INTEGER PRIMARY KEY,
    stash_id TEXT NOT NULL UNIQUE,
    text TEXT NOT NULL CHECK (text <> '' AND length(CAST(text AS BLOB)) <= 1048576),
    saved_at TEXT NOT NULL
);
";
