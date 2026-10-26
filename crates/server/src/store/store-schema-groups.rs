/* v36; members link chats, never own them */
pub const GROUPS_DDL: &str = "
CREATE TABLE chat_groups (
    group_id TEXT PRIMARY KEY,
    fingerprint TEXT NOT NULL,
    title TEXT NOT NULL,
    placement TEXT NOT NULL CHECK (placement IN ('worktree', 'in_folder')),
    project_id TEXT,
    kept_conversation_id TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE chat_group_members (
    group_id TEXT NOT NULL REFERENCES chat_groups (group_id),
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 3),
    /* a failed member has no chat row yet */
    conversation_id TEXT NOT NULL UNIQUE,
    command_id TEXT NOT NULL UNIQUE,
    label TEXT NOT NULL,
    harness TEXT NOT NULL,
    model TEXT,
    effort TEXT,
    state TEXT NOT NULL CHECK (state IN ('started', 'failed')),
    failure TEXT,
    PRIMARY KEY (group_id, position),
    CHECK ((state = 'failed') = (failure IS NOT NULL))
);

CREATE TABLE attachment_links (
    attachment_id TEXT NOT NULL REFERENCES attachments (attachment_id) ON DELETE CASCADE,
    conversation_id TEXT NOT NULL,
    command_id TEXT,
    position INTEGER,
    as_file INTEGER NOT NULL DEFAULT 0 CHECK (as_file IN (0, 1)),
    PRIMARY KEY (attachment_id, conversation_id),
    CHECK ((command_id IS NULL) = (position IS NULL))
);
CREATE INDEX attachment_links_by_command ON attachment_links (command_id, position)
WHERE command_id IS NOT NULL;
";
