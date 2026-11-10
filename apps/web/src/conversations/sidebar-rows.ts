import type {
  AttentionKind,
  ConversationStatus,
} from "../contract/conversation/conversation-contract.ts";
import { settleAfterMs, settleDaysSetting } from "../sidebar/settle/sidebar-settle-settings.ts";
import type { CreationState } from "./use-conversation-creator.ts";

export type RowStatus = ConversationStatus | CreationState["kind"];

export type SidebarRow = {
  id: string;
  title: string;
  status: RowStatus;
  attention: AttentionKind | null;
  lastActivityAt: string | null;
  known: boolean;
  /* output newer than the shared seen point */
  unread: boolean;
};

/* default window, kept for tests */
export const SETTLED_AFTER_MS = 3 * 24 * 60 * 60 * 1000;

/* idle, read, needs nothing, quiet past the setting */
export function isSettled(
  row: SidebarRow,
  now: number,
  afterMs: number = settleAfterMs(settleDaysSetting.get()),
): boolean {
  if (!row.known || row.unread || row.status !== "idle" || row.attention !== null) {
    return false;
  }

  const at = row.lastActivityAt === null ? Number.NaN : Date.parse(row.lastActivityAt);

  return Number.isFinite(at) && now - at > afterMs;
}
