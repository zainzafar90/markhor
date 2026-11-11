import type { Block } from "../../contract/run/block-contract.ts";
import { clampLabel, previewField, shortPath } from "./activity-text.ts";
import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
import { commandLabel } from "../command-label/command-label.ts";
import { activityOf, type Activity } from "../tool/tool-summary.ts";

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

function withTarget(lead: string, target: string | null, fallback: string): string {
  return target === null ? fallback : `${lead} ${target}`;
}

function quoted(value: string | null): string | null {
  return value === null ? null : `\`${value}\``;
}

function pathOf(preview: string): string | null {
  const path = previewField(preview, PATH_KEYS);

  return path === null ? null : shortPath(path);
}

type Tense = "live" | "done";

/* [while running, once finished] */
const VERBS: Record<Exclude<Activity, "todo" | "other">, readonly [string, string]> = {
  command: ["Running", "Ran"],
  edit: ["Editing", "Edited"],
  read: ["Reading", "Read"],
  search: ["Searching for", "Searched for"],
  fetch: ["Fetching", "Fetched"],
};

function verb(activity: keyof typeof VERBS, tense: Tense): string {
  return VERBS[activity][tense === "live" ? 0 : 1];
}

function commandOf(preview: string): string | null {
  const command = previewField(preview, ["command"]);

  return command === null ? null : commandLabel(command);
}

function verbLabel(activity: Activity, preview: string, tense: Tense): string | null {
  switch (activity) {
    case "command": {
      const text = `${verb("command", tense)} a command`;

      return withTarget(verb("command", tense), quoted(commandOf(preview)), text);
    }
    case "edit": {
      return withTarget(verb("edit", tense), pathOf(preview), `${verb("edit", tense)} a file`);
    }
    case "read": {
      return withTarget(verb("read", tense), pathOf(preview), `${verb("read", tense)} a file`);
    }
    case "search": {
      const pattern = previewField(preview, ["pattern", "query"]);

      return withTarget(verb("search", tense), quoted(pattern), "Searching");
    }
    case "fetch": {
      const url = previewField(preview, ["url"]);
      const text = `${verb("fetch", tense)} a page`;

      return withTarget(verb("fetch", tense), url === null ? null : hostOf(url), text);
    }
    case "todo": {
      return tense === "live" ? "Updating the to-do list" : "Updated the to-do list";
    }
    case "other": {
      return null;
    }
  }
}

function subagentLabel(preview: string, tense: Tense): string {
  const description = previewField(preview, ["description"]);
  const head = tense === "live" ? "Running a sub-agent" : "Ran a sub-agent";

  return description === null ? head : `${head}: ${description}`;
}

/* whole preview has one tool; cut ones searched */
function mcpToolName(preview: string): string | null {
  try {
    const parsed: unknown = JSON.parse(preview);
    const name = typeof parsed === "object" && parsed !== null ? Reflect.get(parsed, "tool") : null;

    return typeof name === "string" && name !== "" ? name : null;
  } catch {
    const argumentsAt = preview.indexOf('"arguments"');

    return previewField(argumentsAt < 0 ? preview : preview.slice(0, argumentsAt), ["tool"]);
  }
}

/* Codex wraps MCP calls in one tool name */
function unknownName(tool: Tool): string {
  return tool.name === "mcpToolCall"
    ? (mcpToolName(tool.input_preview) ?? tool.name)
    : tool.name || "a tool";
}

/* plain text only; never rendered as Markdown */
export function toolLabel(tool: Tool, tense: Tense = "live"): string {
  if (SUBAGENTS.has(tool.name.toLowerCase())) {
    return clampLabel(subagentLabel(tool.input_preview, tense));
  }

  const { description: described, stops } = toolFactsOf(tool);

  if (stops !== undefined) {
    return tense === "live" ? "Stopping a background task" : "Stopped a background task";
  }

  if (described !== undefined && activityOf(tool) === "command") {
    return clampLabel(described);
  }

  const known = verbLabel(activityOf(tool), tool.input_preview, tense);
  const other = `${tense === "live" ? "Using" : "Used"} ${unknownName(tool)}`;

  return clampLabel(known ?? other);
}
