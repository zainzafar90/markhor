/* one row per agent; the newest update wins */
pub const V_AGENT_UPDATES: i64 = 54;

pub const AGENT_UPDATES_DDL: &str = "
CREATE TABLE IF NOT EXISTS agent_updates (
    harness TEXT PRIMARY KEY,
    method TEXT NOT NULL,
    outcome TEXT NOT NULL,
    from_version TEXT,
    to_version TEXT,
    exit_code INTEGER,
    message TEXT,
    started_at TEXT NOT NULL,
    ended_at TEXT NOT NULL
) WITHOUT ROWID;
";
