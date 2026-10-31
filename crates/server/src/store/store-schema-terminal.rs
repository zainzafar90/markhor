/* shell groups only, for boot sweep; never content */
pub const TERMINAL_GROUPS_DDL: &str = "
CREATE TABLE terminal_groups (
    process_group INTEGER NOT NULL CHECK (process_group > 1),
    start_marker TEXT NOT NULL,
    PRIMARY KEY (process_group, start_marker)
) WITHOUT ROWID;
";
