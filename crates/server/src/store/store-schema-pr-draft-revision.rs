/* v42; a send drops the draft revision it was made from, not whatever is saved now */
pub const PR_DRAFT_REVISION_DDL: &str = "
ALTER TABLE pr_drafts ADD COLUMN revision INTEGER NOT NULL DEFAULT 1;
";
