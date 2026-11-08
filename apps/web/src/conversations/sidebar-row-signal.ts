import type { AttentionKind } from "../contract/conversation/conversation-contract.ts";
import { chatStatus, STATUS_WORD, type RunOutcome } from "../status/chat-status.ts";
import type { SidebarRow } from "./sidebar-rows.ts";

/* at most one quiet signal per row */
export type RowSignal =
  | { kind: "running" }
  | { kind: "attention"; label: string; short: string }
  | { kind: "note"; label: string; tone: "muted" | "danger" }
  | { kind: "none" };

const ATTENTION_LABEL: Record<AttentionKind, string> = {
  question: "Needs answer",
  approval: "Needs approval",
  recovery: "Needs recovery",
  unknown: "Needs you",
};

const ATTENTION_SHORT: Record<AttentionKind, string> = {
  question: "Answer",
  approval: "Approve",
  recovery: "Recover",
  unknown: "Open",
};

function attentionLabel(attention: AttentionKind | null): string {
  return attention === null ? "Needs attention" : ATTENTION_LABEL[attention];
}

export function rowSignal(
  row: Pick<SidebarRow, "status" | "attention"> & { outcome?: RunOutcome | null },
): RowSignal {
  switch (row.status) {
    case "needs_attention": {
      return {
        kind: "attention",
        label: attentionLabel(row.attention),
        short: row.attention === null ? "Waiting" : ATTENTION_SHORT[row.attention],
      };
    }
    case "running": {
      return { kind: "running" };
    }
    case "queued": {
      return { kind: "note", label: "Queued", tone: "muted" };
    }
    case "paused": {
      const status = chatStatus({
        status: row.status,
        attention: row.attention,
        unread: false,
        outcome: row.outcome,
      });

      return { kind: "note", label: STATUS_WORD[status], tone: "muted" };
    }
    case "creating": {
      return { kind: "note", label: "Creating…", tone: "muted" };
    }
    case "failed": {
      return { kind: "note", label: "Not created", tone: "danger" };
    }
    case "idle":
    case "unknown": {
      return { kind: "none" };
    }
  }
}
