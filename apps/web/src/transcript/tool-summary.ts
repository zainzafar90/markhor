import type { Block } from "../contract/block-contract.ts";

type ToolData = Extract<Block, { kind: "tool" }>;

type Activity = "command" | "edit" | "read" | "search" | "fetch" | "todo" | "other";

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
  websearch: "search",
  webfetch: "fetch",
  todowrite: "todo",
};

const PATH = /"(?:file_path|filePath|path)"\s*:\s*"([^"]+)"/;

function plural(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

function activityOf(tool: ToolData): Activity {
  return ACTIVITY[tool.name.toLowerCase()] ?? "other";
}

function editedFiles(tools: readonly ToolData[]): number {
  const paths = tools.map((tool) => PATH.exec(tool.input_preview)?.[1] ?? tool.block_id);

  return new Set(paths).size;
}

function thoughtPhrase(count: number): string | null {
  if (count === 0) {
    return null;
  }

  return count === 1 ? "thought process" : `thought ${count} times`;
}

/* Zeron's wording: "Ran 3 commands · edited 2 files" */
export function summarizeTools(blocks: readonly (Block | undefined)[]): string {
  const tools = blocks.filter((block): block is ToolData => block?.kind === "tool");
  const thoughts = blocks.filter((block) => block?.kind === "reasoning").length;
  const count = (activity: Activity): number =>
    tools.filter((tool) => activityOf(tool) === activity).length;
  const edits = tools.filter((tool) => activityOf(tool) === "edit");
  const failed = tools.filter((tool) => tool.is_error === true).length;
  const phrases = [
    thoughtPhrase(thoughts),
    count("command") > 0 ? `ran ${plural(count("command"), "command", "commands")}` : null,
    edits.length > 0 ? `edited ${plural(editedFiles(edits), "file", "files")}` : null,
    count("read") > 0 ? `read ${plural(count("read"), "file", "files")}` : null,
    count("search") > 0 ? `searched ${plural(count("search"), "time", "times")}` : null,
    count("fetch") > 0 ? `fetched ${plural(count("fetch"), "page", "pages")}` : null,
    count("todo") > 0 ? "updated todos" : null,
    count("other") > 0 ? `called ${plural(count("other"), "tool", "tools")}` : null,
    failed > 0 ? `${failed} failed` : null,
  ];
  const text = phrases.filter((phrase) => phrase !== null).join(" · ");

  return text.charAt(0).toUpperCase() + text.slice(1);
}
