/* v40; a move is one durable transfer on the hub, a lock per chat, an inbox on the target */
pub const TRANSFER_DDL: &str = "
CREATE TABLE transfers (
    transfer_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    target_conversation_id TEXT NOT NULL,
    source TEXT NOT NULL,
    target TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('preflight', 'locked', 'copied', 'committed', 'failed',
        'unknown')),
    reason TEXT,
    target_touched INTEGER NOT NULL DEFAULT 0 CHECK (target_touched IN (0, 1)),
    lock_sent INTEGER NOT NULL DEFAULT 0 CHECK (lock_sent IN (0, 1)),
    releasing INTEGER NOT NULL DEFAULT 0 CHECK (releasing IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX transfers_open ON transfers (state) WHERE state NOT IN ('committed', 'failed');

CREATE TABLE chat_moves (
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    transfer_id TEXT NOT NULL,
    direction TEXT NOT NULL CHECK (direction IN ('from', 'to')),
    stage TEXT NOT NULL CHECK (stage IN ('moving', 'moved')),
    machine TEXT NOT NULL,
    other_conversation_id TEXT,
    PRIMARY KEY (conversation_id, direction)
) WITHOUT ROWID;

CREATE TABLE transfer_inbox (
    transfer_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('staged', 'applied', 'committed', 'aborted')),
    begin TEXT,
    folder TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE transfer_inbox_blocks (
    transfer_id TEXT NOT NULL REFERENCES transfer_inbox (transfer_id) ON DELETE CASCADE,
    position INTEGER NOT NULL CHECK (position >= 1),
    block TEXT NOT NULL,
    PRIMARY KEY (transfer_id, position)
) WITHOUT ROWID;
";
