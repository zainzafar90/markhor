import { DEFAULT_TOOL_FACTS } from "../contract/run/tool-facts-contract.ts";
import { toolRowLabel } from "../transcript/tool/tool-row-label.ts";
import type { ApprovalKind } from "./approval-kind.ts";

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
