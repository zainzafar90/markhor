import type { ChatUsageReply } from "../contract/agent/usage-summary-contract.ts";
import { refreshLine, type RefreshLine, type RefreshState } from "./usage-refresh-model.ts";
import { chatUsageCell, type Cell } from "./usage-summary-model.ts";

export type ChatUsageState = RefreshState & {
  data: ChatUsageReply | undefined;
  dataUpdatedAt: number;
};

export type ChatUsageView =
  | { kind: "value"; cell: Cell; stale: RefreshLine | null }
  | { kind: "failed"; message: string }
  | { kind: "waiting"; text: string };

/* cached count stays; a failed refresh says so */
export function chatUsageView(query: ChatUsageState): ChatUsageView {
  if (query.data !== undefined) {
    const stale =
      query.isError || query.isPaused
        ? refreshLine(query, query.dataUpdatedAt, "the last count")
        : null;

    return { kind: "value", cell: chatUsageCell(query.data), stale };
  }

  if (query.isError) {
    return { kind: "failed", message: query.error?.message ?? "unknown error" };
  }

  return { kind: "waiting", text: query.isPaused ? "Waits for the connection" : "Counting…" };
}
