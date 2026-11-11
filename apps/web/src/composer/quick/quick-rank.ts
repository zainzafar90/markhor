export const MAX_CHIPS = 4;
export const MAX_REPLY = 32;
export const DEFAULT_REPLIES = ["ping", "continue", "commit and push", "run the tests"] as const;

export type ReplyStats = { n: number; at: number };

export type QuickState = {
  counts: Record<string, ReplyStats>;
  pinned: string[];
  hidden: string[];
};

export const EMPTY_STATE: QuickState = { counts: {}, pinned: [], hidden: [] };

/* trimmed, lower-cased, one short line; else null */
export function normalizeReply(text: string): string | null {
  const reply = text.trim().toLowerCase();

  return reply === "" || reply.length > MAX_REPLY || /[\r\n]/.test(reply) ? null : reply;
}

/* pinned first, then most sent (ties: latest), then defaults */
export function rankReplies(state: QuickState): string[] {
  const counted = Object.entries(state.counts)
    .toSorted(([, a], [, b]) => b.n - a.n || b.at - a.at)
    .map(([text]) => text);
  const ranked = [...state.pinned, ...counted, ...DEFAULT_REPLIES];
  const shown = new Set<string>();

  for (const text of ranked) {
    if (!state.hidden.includes(text)) {
      shown.add(text);
    }
  }

  return [...shown].slice(0, MAX_CHIPS);
}
