import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ApprovalKind } from "./approval-kind.ts";

/* Codex remembers only the exact command or edit */
export function sessionLabel(harness: Harness | null, kind: ApprovalKind): string {
  if (harness === "codex" && kind === "command") {
    return "Allow this command for session";
  }

  if (harness === "codex" && kind === "file_change") {
    return "Allow these edits for session";
  }

  if (harness === "acp") {
    return "Always allow";
  }

  return "Allow for session";
}
