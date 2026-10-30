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
  "share",
  "handoff",
  "accounts",
  "move",
  "acp",
  "shortcuts",
  "onboarding",
] as const;

export type Group = (typeof GROUPS)[number];

/* a browser and the web build, no Markhor server */
export const WEB_GROUPS = ["shortcuts", "onboarding"] as const;

export type WebGroup = (typeof WEB_GROUPS)[number];

export function isWebGroup(group: Group): group is WebGroup {
  return WEB_GROUPS.some((name) => name === group);
}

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
  "share",
  "handoff",
  "accounts",
  "move",
  "acp",
];
