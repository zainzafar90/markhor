import type { Block } from "../../contract/run/block-contract.ts";
import { parkedKind, parkedStepOf, type ParkedStep } from "../step/parked-step.ts";
import { stepSentence } from "../step/step-wording.ts";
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

function countParked(tally: Tally, step: ParkedStep): void {
  const kind = parkedKind(step.name);

  if (kind === "edit") {
    tally.blind += 1;
  } else {
    tally[kind] += 1;
  }
}

export function summarizeTools(blocks: readonly (Block | undefined)[]): string {
  const tally = emptyTally();
  const files = new Set<string>();

  for (const block of blocks) {
    const parked = parkedStepOf(block);

    if (parked !== null) {
      countParked(tally, parked);
    } else if (block?.kind === "tool") {
      countTool(tally, files, block);
    } else if (block?.kind === "reasoning") {
      tally.thoughts += 1;
    }
  }

  return stepSentence({ ...tally, files: files.size });
}
