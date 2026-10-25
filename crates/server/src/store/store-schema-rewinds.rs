/* v28; rewound blocks stay, the pending cut waits on the chat */
pub const REWINDS_DDL: &str = "
ALTER TABLE blocks ADD COLUMN rewind_id TEXT;
ALTER TABLE conversations ADD COLUMN cut TEXT;

CREATE TABLE rewinds (
    rewind_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id) ON DELETE CASCADE,
    drops_run TEXT NOT NULL,
    from_ordinal INTEGER NOT NULL CHECK (from_ordinal >= 1),
    turns INTEGER NOT NULL CHECK (turns >= 1),
    restore_id TEXT,
    files_restored INTEGER NOT NULL DEFAULT 0 CHECK (files_restored >= 0),
    prior_cut TEXT,
    state TEXT NOT NULL CHECK (state IN ('active', 'undone', 'sealed')),
    created_at TEXT NOT NULL
);
CREATE INDEX rewinds_by_chat ON rewinds (conversation_id, created_at);
CREATE INDEX blocks_rewound ON blocks (rewind_id) WHERE rewind_id IS NOT NULL;

CREATE TABLE run_native_turns (
    run_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id) ON DELETE CASCADE,
    turn_ref TEXT NOT NULL CHECK (turn_ref <> '')
);

CREATE TABLE forks (
    conversation_id TEXT PRIMARY KEY REFERENCES conversations (conversation_id) ON DELETE CASCADE,
    source_conversation_id TEXT NOT NULL,
    source_run_id TEXT NOT NULL,
    forked_at TEXT NOT NULL
);
CREATE INDEX forks_by_source ON forks (source_conversation_id, source_run_id);
";
