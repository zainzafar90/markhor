/* v28; one row per repo, shared by every device */
pub const MERGE_METHODS_DDL: &str = "
CREATE TABLE repo_merge_methods (
    repo TEXT PRIMARY KEY CHECK (repo <> ''),
    method TEXT NOT NULL CHECK (method IN ('merge', 'squash', 'rebase'))
) WITHOUT ROWID;
";
