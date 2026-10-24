//! SQLite schema. Triggers enforce append-only journal and immutable receipts
//! inside the database, not merely by convention in Rust.

pub const SCHEMA_VERSION: i64 = 1;

pub const DDL: &str = r#"
CREATE TABLE IF NOT EXISTS environment (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    environment_id TEXT NOT NULL,
    journal_generation INTEGER NOT NULL,
    schema_version INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS conversations (
    conversation_id TEXT PRIMARY KEY,
    revision INTEGER NOT NULL DEFAULT 0,
    next_queue_position INTEGER NOT NULL DEFAULT 1,
    harness TEXT NOT NULL,
    model TEXT NOT NULL,
    permission_policy_ref TEXT NOT NULL,
    workspace TEXT NOT NULL,
    settings_revision INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS events (
    event_seq INTEGER PRIMARY KEY AUTOINCREMENT,
    journal_generation INTEGER NOT NULL,
    schema_version INTEGER NOT NULL,
    conversation_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    causal_command_id TEXT,
    payload TEXT NOT NULL,
    committed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS commands (
    command_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations(conversation_id),
    kind TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    submitted_text TEXT NOT NULL,
    submitted_overrides TEXT NOT NULL,
    origin_device TEXT NOT NULL,
    acceptance_state TEXT NOT NULL,
    queue_position INTEGER NOT NULL,
    journal_generation INTEGER NOT NULL,
    event_seq INTEGER NOT NULL UNIQUE REFERENCES events(event_seq),
    resulting_revision INTEGER NOT NULL,
    accepted_at TEXT NOT NULL,
    snap_harness TEXT NOT NULL,
    snap_model TEXT NOT NULL,
    snap_permission_policy_ref TEXT NOT NULL,
    snap_workspace TEXT NOT NULL,
    snap_settings_revision INTEGER NOT NULL,
    UNIQUE (conversation_id, queue_position)
);

CREATE TABLE IF NOT EXISTS queue_items (
    command_id TEXT PRIMARY KEY REFERENCES commands(command_id),
    conversation_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    status TEXT NOT NULL,
    status_revision INTEGER NOT NULL DEFAULT 1,
    UNIQUE (conversation_id, position)
);

CREATE TABLE IF NOT EXISTS projection_meta (
    name TEXT PRIMARY KEY,
    schema_version INTEGER NOT NULL,
    journal_generation INTEGER NOT NULL,
    watermark INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS queue_view (
    conversation_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    command_id TEXT NOT NULL,
    model TEXT NOT NULL,
    event_seq INTEGER NOT NULL,
    PRIMARY KEY (conversation_id, position)
);

CREATE TRIGGER IF NOT EXISTS events_append_only_update
BEFORE UPDATE ON events BEGIN SELECT RAISE(ABORT, 'events are append-only'); END;
CREATE TRIGGER IF NOT EXISTS events_append_only_delete
BEFORE DELETE ON events BEGIN SELECT RAISE(ABORT, 'events are append-only'); END;
CREATE TRIGGER IF NOT EXISTS commands_receipt_immutable
BEFORE UPDATE ON commands BEGIN SELECT RAISE(ABORT, 'receipts are immutable'); END;
CREATE TRIGGER IF NOT EXISTS commands_receipt_no_delete
BEFORE DELETE ON commands BEGIN SELECT RAISE(ABORT, 'receipts are immutable'); END;
"#;
