/* v37; agent tools stay off until a person turns them on */
pub const AGENT_MCP_DDL: &str = "
CREATE TABLE project_agent_tools (
    project_id TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL CHECK (enabled IN (0, 1))
) WITHOUT ROWID;

CREATE TABLE agent_creations (
    result_id TEXT PRIMARY KEY,
    parent_conversation_id TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('chat', 'task')),
    created_at INTEGER NOT NULL
) WITHOUT ROWID;
CREATE INDEX agent_creations_by_parent
    ON agent_creations (parent_conversation_id, kind, created_at);
";
