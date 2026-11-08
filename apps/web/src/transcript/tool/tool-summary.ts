import type { Block } from "../../contract/run/block-contract.ts";
import {
  toolFactsOf,
  type ToolFacts,
  type ToolKind,
} from "../../contract/run/tool-facts-contract.ts";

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

type Tally = Record<Activity, number> & {
  thoughts: number;
  failed: number;
  blind: number;
  agents: number;
  editing: number;
};

function plural(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

/* facts name kinds the list lacks */
const ACTIVITY_OF_KIND: Partial<Record<ToolKind, Activity>> = {
  read: "read",
  edit: "edit",
  command: "command",
  search: "search",
  web: "fetch",
};

export function activityOf(tool: Pick<ToolData, "name"> & { facts?: ToolFacts }): Activity {
  const named = ACTIVITY[tool.name.toLowerCase()];

  return named ?? ACTIVITY_OF_KIND[toolFactsOf(tool).kind] ?? "other";
}

/* paths a call edits; facts cover cuts */
function editPaths(tool: ToolData): string[] {
  const found = [...tool.input_preview.matchAll(EDIT_PATH)]
    .map((match) => (match[1] ?? match[2] ?? "").trim())
    .filter((path) => path.length > 0);
  const { target } = toolFactsOf(tool);

  return found.length === 0 && target !== null ? [target] : found;
}

function countTool(tally: Tally, files: Set<string>, tool: ToolData): void {
  const activity = activityOf(tool);

  if (toolFactsOf(tool).kind === "agent") {
    tally.agents += 1;
  } else {
    tally[activity] += 1;
  }

  tally.failed += tool.is_error === true ? 1 : 0;

  if (activity !== "edit") {
    return;
  }

  tally.editing += tool.is_error === null ? 1 : 0;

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

type Part = { weight: number; text: string };

function part(weight: number, text: string): Part {
  return { weight, text };
}

/* the two biggest kinds, in their usual order */
function topTwo(parts: readonly Part[]): string[] {
  const kept = parts
    .filter((each) => each.weight > 0)
    .map((each, order) => ({ ...each, order }))
    .toSorted((left, right) => right.weight - left.weight || left.order - right.order)
    .slice(0, 2)
    .toSorted((left, right) => left.order - right.order);

  return kept.map((each) => each.text);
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
    agents: 0,
    editing: 0,
  };
}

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

  const work = topTwo([
    part(tally.command, `ran ${plural(tally.command, "command", "commands")}`),
    part(
      files.size,
      `${tally.editing > 0 ? "editing" : "edited"} ${plural(files.size, "file", "files")}`,
    ),
    part(
      tally.blind,
      `${tally.editing > 0 ? "making" : "made"} ${plural(tally.blind, "edit", "edits")}`,
    ),
    part(tally.read, `read ${plural(tally.read, "file", "files")}`),
    part(tally.search, `searched ${plural(tally.search, "time", "times")}`),
    part(tally.fetch, `fetched ${plural(tally.fetch, "page", "pages")}`),
    part(tally.agents, `started ${plural(tally.agents, "agent", "agents")}`),
    part(tally.todo, "updated todos"),
    part(tally.other, `called ${plural(tally.other, "tool", "tools")}`),
  ]);
  const thought = thoughtPhrase(tally.thoughts);
  const failed = tally.failed > 0 ? [`${tally.failed} failed`] : [];
  const lead = work.length === 0 && thought !== null ? [thought] : work;
  const text = [...lead, ...failed].join(" · ");

  return text.charAt(0).toUpperCase() + text.slice(1);
}
