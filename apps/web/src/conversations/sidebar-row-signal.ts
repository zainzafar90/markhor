import type { AttentionKind } from "../contract/conversation-contract.ts";
import type { SidebarRow } from "./sidebar-rows.ts";

/* at most one quiet signal per row */
export type RowSignal =
  | { kind: "running" }
  | { kind: "attention"; label: string }
  | { kind: "note"; label: string; tone: "muted" | "danger" }
  | { kind: "time"; at: string }
  | { kind: "none" };

const ATTENTION_LABEL: Record<AttentionKind, string> = {
  question: "Needs answer",
  approval: "Needs approval",
  recovery: "Needs recovery",
};

export function attentionLabel(attention: AttentionKind | null): string {
  return attention === null ? "Needs attention" : ATTENTION_LABEL[attention];
}

export function rowSignal(
  row: Pick<SidebarRow, "status" | "attention" | "lastActivityAt">,
): RowSignal {
  switch (row.status) {
    case "needs_attention": {
      return { kind: "attention", label: attentionLabel(row.attention) };
    }
    case "running": {
      return { kind: "running" };
    }
    case "queued": {
      return { kind: "note", label: "Queued", tone: "muted" };
    }
    case "paused": {
      return { kind: "note", label: "Paused", tone: "muted" };
    }
    case "creating": {
      return { kind: "note", label: "Creating…", tone: "muted" };
    }
    case "failed": {
      return { kind: "note", label: "Not created", tone: "danger" };
    }
    case "idle": {
      return row.lastActivityAt === null
        ? { kind: "none" }
        : { kind: "time", at: row.lastActivityAt };
    }
  }
}
