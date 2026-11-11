import { normalizeReply, type QuickState } from "./quick-rank.ts";

const KEEP_COUNTED = 40;

function without(list: readonly string[], text: string): string[] {
  return list.filter((each) => each !== text);
}

export function withSent(state: QuickState, text: string, now: number): QuickState {
  const reply = normalizeReply(text);

  if (reply === null) {
    return state;
  }

  const counts = { ...state.counts, [reply]: { n: (state.counts[reply]?.n ?? 0) + 1, at: now } };
  const kept = Object.entries(counts)
    .toSorted(([, a], [, b]) => b.n - a.n || b.at - a.at)
    .slice(0, KEEP_COUNTED);

  return { ...state, counts: Object.fromEntries(kept) };
}

export function withPinToggled(state: QuickState, text: string): QuickState {
  const pinned = state.pinned.includes(text)
    ? without(state.pinned, text)
    : [...state.pinned, text];

  return { ...state, pinned };
}

export function withRemoved(state: QuickState, text: string): QuickState {
  const { [text]: _gone, ...counts } = state.counts;

  return {
    counts,
    pinned: without(state.pinned, text),
    hidden: [...without(state.hidden, text), text],
  };
}

/* an added reply is pinned */
export function withAdded(state: QuickState, text: string): QuickState {
  const reply = normalizeReply(text);

  if (reply === null) {
    return state;
  }

  return {
    ...state,
    pinned: [...without(state.pinned, reply), reply],
    hidden: without(state.hidden, reply),
  };
}
