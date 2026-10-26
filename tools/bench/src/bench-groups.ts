/* input (S9, S10) is Chromium only */
/* checkpoints (S19), rewind (S20), turn-diffs (S22), project-search (S26) and prs (S29) need no browser */
export const GROUPS = [
  "phase",
  "import",
  "composer",
  "input",
  "layout",
  "activity",
  "git",
  "checkpoints",
  "rewind",
  "project-search",
  "turn-diffs",
  "reply-comments",
  "rich-replies",
  "file-tree",
  "file-editor",
  "dictation",
  "prs",
] as const;

export type Group = (typeof GROUPS)[number];

export const NO_BROWSER_GROUPS: readonly Group[] = [
  "checkpoints",
  "rewind",
  "turn-diffs",
  "project-search",
  "prs",
];
