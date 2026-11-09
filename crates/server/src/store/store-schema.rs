pub const SCHEMA_VERSION: i64 = crate::store::schema_transcript_boundary::V_TRANSCRIPT_BOUNDARY;

pub const DDL: &str = r#"
CREATE TABLE environment (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    environment_id TEXT NOT NULL,
    journal_generation INTEGER NOT NULL,
    schema_version INTEGER NOT NULL
);

CREATE TABLE journal (
    seq INTEGER PRIMARY KEY,
    generation INTEGER NOT NULL,
    conversation_id TEXT,
    run_id TEXT,
    command_id TEXT,
    type TEXT NOT NULL,
    envelope TEXT NOT NULL
);
CREATE INDEX journal_by_command ON journal (command_id, type);

CREATE TRIGGER journal_gapless BEFORE INSERT ON journal
WHEN NEW.seq IS NOT (SELECT COALESCE(MAX(seq), 0) + 1 FROM journal)
BEGIN SELECT RAISE(ABORT, 'journal seq must be gapless'); END;
CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
CREATE TRIGGER journal_no_delete BEFORE DELETE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;

CREATE TABLE conversations (
    conversation_id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    cwd TEXT NOT NULL,
    default_model TEXT NOT NULL,
    request_title TEXT,
    request_cwd TEXT,
    native_session_id TEXT NOT NULL,
    revision INTEGER NOT NULL DEFAULT 0,
    next_queue_position INTEGER NOT NULL DEFAULT 1,
    next_ordinal INTEGER NOT NULL DEFAULT 1,
    queue_paused_reason TEXT,
    last_activity_at TEXT NOT NULL,
    harness TEXT NOT NULL CHECK (harness IN ('claude', 'codex', 'opencode', 'pi', 'acp', 'cursor', 'fake')),
    resume_session_id TEXT
);

CREATE TABLE receipts (
    command_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    kind TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    text TEXT NOT NULL,
    model TEXT,
    expected_run_id TEXT,
    queue_position INTEGER NOT NULL,
    seq INTEGER NOT NULL UNIQUE REFERENCES journal (seq),
    revision INTEGER NOT NULL,
    accepted_at TEXT NOT NULL,
    harness TEXT NOT NULL,
    snapshot_model TEXT NOT NULL,
    cwd TEXT NOT NULL
);
CREATE UNIQUE INDEX receipts_queue_position ON receipts (conversation_id, queue_position)
WHERE kind = 'queue_next';

CREATE TRIGGER receipts_no_update BEFORE UPDATE ON receipts
BEGIN SELECT RAISE(ABORT, 'receipts are immutable'); END;
CREATE TRIGGER receipts_no_delete BEFORE DELETE ON receipts
BEGIN SELECT RAISE(ABORT, 'receipts are immutable'); END;

CREATE TABLE command_states (
    command_id TEXT PRIMARY KEY REFERENCES receipts (command_id),
    conversation_id TEXT NOT NULL,
    queue_position INTEGER NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('queued', 'dispatching', 'running', 'completed',
        'failed', 'interrupted', 'dispatch_unknown', 'cancelled', 'steering', 'delivered')),
    run_id TEXT UNIQUE,
    resolution TEXT CHECK (resolution IN ('cancel', 'mark_done'))
);
CREATE UNIQUE INDEX one_active_run ON command_states (conversation_id)
WHERE status IN ('dispatching', 'running');
CREATE INDEX queued_commands ON command_states (conversation_id, queue_position)
WHERE status = 'queued';

CREATE TABLE blocks (
    conversation_id TEXT NOT NULL,
    ordinal INTEGER NOT NULL,
    block_id TEXT NOT NULL UNIQUE,
    command_id TEXT,
    run_id TEXT,
    kind TEXT NOT NULL,
    text TEXT,
    tool_id TEXT,
    name TEXT,
    input_preview TEXT,
    input_blob_id TEXT,
    is_error INTEGER,
    output_preview TEXT,
    blob_id TEXT,
    run_status TEXT,
    error TEXT,
    PRIMARY KEY (conversation_id, ordinal)
);

CREATE TABLE blobs (
    blob_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    content TEXT NOT NULL
);
CREATE TRIGGER blobs_no_update BEFORE UPDATE ON blobs
BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
"#;

/* v3; the block reads its status here */
pub const APPROVALS_DDL: &str = "
CREATE TABLE approvals (
    approval_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    command_id TEXT NOT NULL REFERENCES receipts (command_id),
    run_id TEXT NOT NULL,
    native_id TEXT NOT NULL,
    tool_name TEXT NOT NULL,
    summary TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('pending', 'allowed', 'denied', 'expired')),
    requested_at TEXT NOT NULL,
    resolved_at TEXT,
    UNIQUE (run_id, native_id)
);
CREATE INDEX pending_approvals ON approvals (conversation_id) WHERE status = 'pending';
";

/* v6; NULL means the create title stands */
pub const TITLES_DDL: &str = "
ALTER TABLE conversations ADD COLUMN title_source TEXT CHECK (title_source IN ('auto', 'user'));
";

const SEARCHED_KINDS: &str = "('user_text', 'assistant_text', 'tool')";

pub fn search_body(row: &str) -> String {
    format!(
        "CASE {row}.kind WHEN 'tool'
            THEN COALESCE({row}.input_preview, '') || char(10) || COALESCE({row}.output_preview, '')
            ELSE COALESCE({row}.text, '') END"
    )
}

/* rowid key; rebuild the index after any VACUUM */
pub fn search_ddl() -> String {
    let new_body = search_body("NEW");

    format!(
        "CREATE VIRTUAL TABLE block_search USING fts5 (body, prefix = '2 3');

        CREATE TRIGGER block_search_insert AFTER INSERT ON blocks
        WHEN NEW.kind IN {SEARCHED_KINDS}
        BEGIN INSERT INTO block_search (rowid, body) VALUES (NEW.rowid, {new_body}); END;

        CREATE TRIGGER block_search_update AFTER UPDATE OF text, input_preview, output_preview
        ON blocks WHEN NEW.kind IN {SEARCHED_KINDS}
        BEGIN
            DELETE FROM block_search WHERE rowid = OLD.rowid;
            INSERT INTO block_search (rowid, body) VALUES (NEW.rowid, {new_body});
        END;"
    )
}

pub fn search_backfill() -> String {
    format!(
        "INSERT INTO block_search (rowid, body)
         SELECT b.rowid, {} FROM blocks b WHERE b.kind IN {SEARCHED_KINDS}",
        search_body("b")
    )
}
