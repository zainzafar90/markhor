import type { Block } from "../../contract/run/block-contract.ts";

type ToolData = Extract<Block, { kind: "tool" }>;

export type Activity = "command" | "edit" | "read" | "search" | "fetch" | "todo" | "other";

/* Claude, Codex, OpenCode and Pi tool names */
const ACTIVITY: Record<string, Activity> = {
  bash: "command",
  shell: "command",
  commandexecution: "command",
  exec_command: "command",
  local_shell: "command",
  edit: "edit",
  write: "edit",
  multiedit: "edit",
  notebookedit: "edit",
  filechange: "edit",
  apply_patch: "edit",
  patch: "edit",
  read: "read",
  view: "read",
  ls: "read",
  list: "read",
  grep: "search",
  glob: "search",
  find: "search",
  codesearch: "search",
  search: "search",
  websearch: "search",
  webfetch: "fetch",
  todowrite: "todo",
  update_plan: "todo",
  taskcreate: "todo",
  taskupdate: "todo",
  tasklist: "todo",
};

const EDIT_PATH =
  /"(?:file_path|filePath|path)"\s*:\s*"([^"]+)"|\*\*\* (?:Add|Update|Delete) File: ([^\\"\n]+)/g;

type Tally = Record<Activity, number> & { thoughts: number; failed: number; blind: number };

function plural(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

export function activityOf(tool: Pick<ToolData, "name">): Activity {
  return ACTIVITY[tool.name.toLowerCase()] ?? "other";
}

/* all paths a call edits */
function editPaths(tool: ToolData): string[] {
  return [...tool.input_preview.matchAll(EDIT_PATH)]
    .map((match) => (match[1] ?? match[2] ?? "").trim())
    .filter((path) => path.length > 0);
}

function countTool(tally: Tally, files: Set<string>, tool: ToolData): void {
  const activity = activityOf(tool);

  tally[activity] += 1;
  tally.failed += tool.is_error === true ? 1 : 0;

  if (activity !== "edit") {
    return;
  }

  const paths = editPaths(tool);

  paths.forEach((path) => files.add(path));
  tally.blind += paths.length === 0 ? 1 : 0;
}

function thoughtPhrase(count: number): string | null {
  if (count === 0) {
    return null;
  }

  return count === 1 ? "thought process" : `thought ${count} times`;
}

function phrase(count: number, text: string): string | null {
  return count > 0 ? text : null;
}

function emptyTally(): Tally {
  return {
    command: 0,
    edit: 0,
    read: 0,
    search: 0,
    fetch: 0,
    todo: 0,
    other: 0,
    thoughts: 0,
    failed: 0,
    blind: 0,
  };
}

/* Zeron's wording: "Ran 3 commands · edited 2 files" */
export function summarizeTools(blocks: readonly (Block | undefined)[]): string {
  const tally = emptyTally();
  const files = new Set<string>();

  for (const block of blocks) {
    if (block?.kind === "tool") {
      countTool(tally, files, block);
    } else if (block?.kind === "reasoning") {
      tally.thoughts += 1;
    }
  }

  const phrases = [
    thoughtPhrase(tally.thoughts),
    phrase(tally.command, `ran ${plural(tally.command, "command", "commands")}`),
    phrase(files.size, `edited ${plural(files.size, "file", "files")}`),
    phrase(tally.blind, `made ${plural(tally.blind, "edit", "edits")}`),
    phrase(tally.read, `read ${plural(tally.read, "file", "files")}`),
    phrase(tally.search, `searched ${plural(tally.search, "time", "times")}`),
    phrase(tally.fetch, `fetched ${plural(tally.fetch, "page", "pages")}`),
    phrase(tally.todo, "updated todos"),
    phrase(tally.other, `called ${plural(tally.other, "tool", "tools")}`),
    phrase(tally.failed, `${tally.failed} failed`),
  ];
  const text = phrases.filter((part) => part !== null).join(" · ");

  return text.charAt(0).toUpperCase() + text.slice(1);
}
