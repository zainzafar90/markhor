/* v42; a send drops the draft revision it was made from; a revision is never reused */
pub const PR_DRAFT_REVISION_DDL: &str = "
ALTER TABLE pr_drafts ADD COLUMN revision INTEGER NOT NULL DEFAULT 1;
CREATE TABLE pr_draft_clock (
    only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
    value INTEGER NOT NULL
);
INSERT INTO pr_draft_clock (only_row, value) VALUES (1, 1);
";
