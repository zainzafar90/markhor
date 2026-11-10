import type { AccountView } from "../contract/agent/account-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { SessionRow } from "../contract/transfer/session-import-contract.ts";

/* the agents whose session files Markhor reads */
const IMPORTABLE: readonly Harness[] = ["claude", "codex", "opencode"];

type RowState =
  | { kind: "ready" }
  | { kind: "in_markhor"; conversationId: string }
  | { kind: "greyed"; reason: string };

export function importableHarnesses(enabled: readonly Harness[]): Harness[] {
  return IMPORTABLE.filter((harness) => enabled.includes(harness));
}

export function rowState(row: SessionRow): RowState {
  if (row.conversation_id !== null) {
    return { kind: "in_markhor", conversationId: row.conversation_id };
  }

  if (row.readiness.state === "unreadable") {
    return { kind: "greyed", reason: row.readiness.reason };
  }

  return { kind: "ready" };
}

/* quiet unless the agent has an added account */
export function accountNote(
  row: SessionRow,
  harness: Harness,
  accounts: readonly AccountView[],
): string | null {
  return accounts.some((account) => account.harness === harness) ? row.account : null;
}

export function formatSize(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B`;
  }

  if (bytes < 1024 * 1024) {
    return `${Math.round(bytes / 1024)} KB`;
  }

  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

/* session ids are UUIDs; trims a pasted id */
export function pastedSessionId(text: string): string | null {
  const id = text.trim().toLowerCase();

  return /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(id) ? id : null;
}

export function skippedLine(skipped: number): string {
  const noun = skipped === 1 ? "message" : "messages";

  return skipped === 0
    ? "The whole session is shown."
    : `Earlier history stays in the agent's own session. ${skipped} ${noun} not shown.`;
}
