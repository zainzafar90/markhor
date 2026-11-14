import { DEFAULT_TOOL_FACTS } from "../contract/run/tool-facts-contract.ts";
import { toolRowLabel } from "../transcript/tool/tool-row-label.ts";
import { activityOf } from "../transcript/tool/tool-summary.ts";

export type ApprovalKind = "command" | "file_change" | "file_read" | "web" | "plan" | "other";

const WEB_TOOLS: readonly string[] = ["webfetch", "websearch"];

export function approvalKind(toolName: string): ApprovalKind {
  const name = toolName.toLowerCase();

  if (name === "exitplanmode") {
    return "plan";
  }

  if (WEB_TOOLS.includes(name)) {
    return "web";
  }

  switch (activityOf({ name: toolName })) {
    case "command": {
      return "command";
    }
    case "edit": {
      return "file_change";
    }
    case "read": {
      return "file_read";
    }
    default: {
      return "other";
    }
  }
}

const KIND_LABEL: Record<Exclude<ApprovalKind, "other">, string> = {
  command: "Command",
  file_change: "File change",
  file_read: "File read",
  web: "Web",
  plan: "Plan",
};

/* an unclassified tool shows its own name */
export function approvalKindLabel(kind: ApprovalKind, toolName: string): string {
  return kind === "other" ? toolName : KIND_LABEL[kind];
}

export function firstLine(text: string): string {
  return text.split("\n", 1)[0] ?? "";
}

const PATH_KEYS = ["file_path", "path", "notebook_path"] as const;

function pathIn(summary: string): string | null {
  try {
    const value: unknown = JSON.parse(summary);

    if (typeof value !== "object" || value === null) {
      return null;
    }

    const found = PATH_KEYS.map((key) => Reflect.get(value, key)).find(
      (path) => typeof path === "string" && path !== "",
    );

    return typeof found === "string" ? found : null;
  } catch {
    /* not JSON: the summary is already words */
    return null;
  }
}

function readLabel(path: string, toolName: string): ReturnType<typeof toolRowLabel> {
  return toolRowLabel({ ...DEFAULT_TOOL_FACTS, kind: "read", target: path }, toolName);
}

/* card body: the whole path, in words */
export function approvalBodyText(kind: ApprovalKind, toolName: string, summary: string): string {
  const path = kind === "file_read" ? pathIn(summary) : null;

  return path === null ? summary : `${readLabel(path, toolName)?.verb ?? "Read"} ${path}`;
}

/* answered row: same wording as a step row */
export function approvalRowText(kind: ApprovalKind, toolName: string, summary: string): string {
  const path = kind === "file_read" ? pathIn(summary) : null;
  const label = path === null ? null : readLabel(path, toolName);

  return label === null || label === undefined
    ? summary
    : `${label.verb} ${label.target ?? ""}`.trim();
}
