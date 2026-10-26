/* thread_id is empty unless the draft is a reply */
pub const PR_DRAFTS_DDL: &str = "
CREATE TABLE pr_drafts (
    repo TEXT NOT NULL,
    number INTEGER NOT NULL CHECK (number > 0),
    kind TEXT NOT NULL CHECK (kind IN ('comment', 'reply', 'review')),
    thread_id TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL,
    body TEXT NOT NULL CHECK (json_valid(body)),
    PRIMARY KEY (repo, number, kind, thread_id),
    CHECK ((kind = 'reply') = (thread_id <> ''))
) WITHOUT ROWID;
";
