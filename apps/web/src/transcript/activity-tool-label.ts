import type { Block } from "../contract/block-contract.ts";
import { clampLabel, previewField, shortPath } from "./activity-text.ts";
import { activityOf, type Activity } from "./tool-summary.ts";

type Tool = Extract<Block, { kind: "tool" }>;

const PATH_KEYS = ["file_path", "filePath", "path"];
const SUBAGENTS = new Set(["task", "agent"]);

function hostOf(url: string): string {
  try {
    return new URL(url).host;
  } catch {
    /* not a full URL; show as given */
    return url;
  }
}

function withTarget(verb: string, target: string | null, fallback: string): string {
  return target === null ? fallback : `${verb} ${target}`;
}

function quoted(value: string | null): string | null {
  return value === null ? null : `\`${value}\``;
}

function pathOf(preview: string): string | null {
  const path = previewField(preview, PATH_KEYS);

  return path === null ? null : shortPath(path);
}

function verbLabel(activity: Activity, preview: string): string | null {
  switch (activity) {
    case "command": {
      return withTarget("Running", quoted(previewField(preview, ["command"])), "Running a command");
    }
    case "edit": {
      return withTarget("Editing", pathOf(preview), "Editing a file");
    }
    case "read": {
      return withTarget("Reading", pathOf(preview), "Reading a file");
    }
    case "search": {
      const pattern = previewField(preview, ["pattern", "query"]);

      return withTarget("Searching for", quoted(pattern), "Searching");
    }
    case "fetch": {
      const url = previewField(preview, ["url"]);

      return withTarget("Fetching", url === null ? null : hostOf(url), "Fetching a page");
    }
    case "todo": {
      return "Updating the to-do list";
    }
    case "other": {
      return null;
    }
  }
}

function subagentLabel(preview: string): string {
  const description = previewField(preview, ["description"]);

  return description === null ? "Running a sub-agent" : `Running a sub-agent: ${description}`;
}

/* Codex wraps MCP calls in one tool name */
function unknownName(tool: Tool): string {
  return tool.name === "mcpToolCall"
    ? (previewField(tool.input_preview, ["tool"]) ?? tool.name)
    : tool.name;
}

/* plain text only; never rendered as Markdown */
export function toolLabel(tool: Tool): string {
  if (SUBAGENTS.has(tool.name.toLowerCase())) {
    return clampLabel(subagentLabel(tool.input_preview));
  }

  const known = verbLabel(activityOf(tool), tool.input_preview);

  return clampLabel(known ?? `Using ${unknownName(tool)}`);
}
