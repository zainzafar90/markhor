/* input (S9, S10) is Chromium only; voice (S44) runs a browser with a fake app voice */
/* checkpoints (S19), rewind (S20), turn-diffs (S22), project-search (S26), prs (S29), pr-review (S30), schedule (S42), terminal (S41), fan-out (S43), agents (S45), preview (S40) and mcp (S46) need no browser */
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
  "pr-review",
  "schedule",
  "terminal",
  "fan-out",
  "voice",
  "agents",
  "preview",
  "mcp",
] as const;

export type Group = (typeof GROUPS)[number];

export const NO_BROWSER_GROUPS: readonly Group[] = [
  "checkpoints",
  "rewind",
  "turn-diffs",
  "project-search",
  "prs",
  "pr-review",
  "schedule",
  "terminal",
  "fan-out",
  "agents",
  "preview",
  "mcp",
];
