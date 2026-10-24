import type {
  AttentionKind,
  ConversationStatus,
  ConversationSummary,
} from "../contract/conversation-contract.ts";
import type { CreationState } from "./use-conversation-creator.ts";

export type RowStatus = ConversationStatus | CreationState["kind"];

export type SidebarRow = {
  id: string;
  title: string;
  status: RowStatus;
  attention: AttentionKind | null;
  lastActivityAt: string | null;
  known: boolean;
};

export type SidebarSections = { active: SidebarRow[]; settled: SidebarRow[] };

export const SETTLED_AFTER_MS = 3 * 24 * 60 * 60 * 1000;

export function sidebarRows(
  list: readonly ConversationSummary[],
  creations: ReadonlyMap<string, CreationState>,
): SidebarRow[] {
  const known = new Set(list.map((item) => item.conversation_id));
  const pending = [...creations]
    .filter(([id]) => !known.has(id))
    .map(([id, state]): SidebarRow => ({
      id,
      title: "New chat",
      status: state.kind,
      attention: null,
      lastActivityAt: null,
      known: false,
    }));

  return [
    ...pending,
    ...list.map((item): SidebarRow => ({
      id: item.conversation_id,
      title: item.title,
      status: item.status,
      attention: item.attention,
      lastActivityAt: item.last_activity_at,
      known: true,
    })),
  ];
}

/* idle, needs nothing, quiet for three days */
export function isSettled(row: SidebarRow, now: number): boolean {
  if (!row.known || row.status !== "idle" || row.attention !== null) {
    return false;
  }

  const at = row.lastActivityAt === null ? Number.NaN : Date.parse(row.lastActivityAt);

  return Number.isFinite(at) && now - at > SETTLED_AFTER_MS;
}

export function sidebarSections(rows: readonly SidebarRow[], now: number): SidebarSections {
  const active: SidebarRow[] = [];
  const settled: SidebarRow[] = [];

  for (const row of rows) {
    (isSettled(row, now) ? settled : active).push(row);
  }

  return { active, settled };
}

/* the order ⌘1–9 and ⌘↑/↓ walk */
export function visibleChatIds(sections: SidebarSections, settledOpen: boolean): string[] {
  const rows = settledOpen ? [...sections.active, ...sections.settled] : sections.active;

  return rows.map((row) => row.id);
}
