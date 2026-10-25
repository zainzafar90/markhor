/* v15; parked agents are killed at boot */
pub const WARM_DDL: &str = "
CREATE TABLE server_settings (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    warm_chats TEXT NOT NULL DEFAULT 'on' CHECK (warm_chats IN ('on', 'off')),
    warm_cap TEXT NOT NULL DEFAULT 'two' CHECK (warm_cap IN ('two', 'five', 'unlimited'))
);
INSERT INTO server_settings (singleton) VALUES (1);

CREATE TABLE warm_processes (
    conversation_id TEXT PRIMARY KEY REFERENCES conversations (conversation_id),
    process_group INTEGER NOT NULL CHECK (process_group > 1),
    start_marker TEXT NOT NULL CHECK (start_marker <> '')
);
";
