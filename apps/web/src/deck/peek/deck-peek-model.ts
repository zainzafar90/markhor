import type { Block } from "../../contract/run/block-contract.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";

export const PEEK_OPEN_MS = 400;
export const PEEK_CLOSE_MS = 300;

export type PeekState =
  | { kind: "closed" }
  | { kind: "pending"; id: string }
  | {
      kind: "open";
      id: string;
      via: "hover" | "key";
      leaving: boolean;
      focused: boolean;
      draft: boolean;
    };

export type PeekEvent =
  | { type: "enter"; id: string }
  | { type: "leave" }
  | { type: "key"; id: string }
  | { type: "close" }
  | { type: "retain"; focused?: boolean; draft?: boolean }
  | { type: "timer" };

/* ms until "timer" event; null cancels any */
type PeekStep = { state: PeekState; timer: number | null };

const CLOSED: PeekStep = { state: { kind: "closed" }, timer: null };

function entered(state: PeekState, id: string): PeekStep {
  if (state.kind === "open" && (state.via === "key" || state.focused || state.draft)) {
    return { state: state.id === id ? { ...state, leaving: false } : state, timer: null };
  }

  if (state.kind === "open") {
    return { state: { ...state, id, leaving: false }, timer: null };
  }

  return { state: { kind: "pending", id }, timer: PEEK_OPEN_MS };
}

function left(state: PeekState): PeekStep {
  if (state.kind === "open" && state.via === "hover") {
    return {
      state: { ...state, leaving: true },
      timer: state.focused || state.draft ? null : PEEK_CLOSE_MS,
    };
  }

  if (state.kind === "pending") {
    return CLOSED;
  }

  return { state, timer: null };
}

function fired(state: PeekState): PeekStep {
  if (state.kind === "pending") {
    return {
      state: {
        kind: "open",
        id: state.id,
        via: "hover",
        leaving: false,
        focused: false,
        draft: false,
      },
      timer: null,
    };
  }

  if (state.kind === "open" && state.leaving && !state.focused && !state.draft) {
    return CLOSED;
  }

  return { state, timer: null };
}

export function peekStep(state: PeekState, event: PeekEvent): PeekStep {
  switch (event.type) {
    case "enter": {
      return entered(state, event.id);
    }
    case "leave": {
      return left(state);
    }
    case "key": {
      return {
        state: {
          kind: "open",
          id: event.id,
          via: "key",
          leaving: false,
          focused: false,
          draft: false,
        },
        timer: null,
      };
    }
    case "retain": {
      if (state.kind !== "open") {
        return { state, timer: null };
      }

      const focused = event.focused ?? state.focused;
      const draft = event.draft ?? state.draft;
      const next =
        focused === state.focused && draft === state.draft ? state : { ...state, focused, draft };
      const closing = next.via === "hover" && next.leaving && !next.focused && !next.draft;

      return { state: next, timer: closing ? PEEK_CLOSE_MS : null };
    }
    case "close": {
      return CLOSED;
    }
    case "timer": {
      return fired(state);
    }
  }
}

const EDGE = 8;

/* keeps the card inside the window */
export function peekTop(anchorTop: number, windowHeight: number, peekHeight: number): number {
  return Math.max(EDGE, Math.min(anchorTop, windowHeight - peekHeight - EDGE));
}

export type Exchange = { user: string | null; agent: string | null };

export function lastExchange(blocks: readonly Block[]): Exchange {
  let user: Extract<Block, { kind: "user_text" }> | null = null;
  let agent: Extract<Block, { kind: "assistant_text" }> | null = null;

  for (const block of blocks) {
    if (block.rewound !== undefined) {
      continue;
    }

    if (
      block.kind === "user_text" &&
      block.text.trim() !== "" &&
      (user === null || block.ordinal > user.ordinal)
    ) {
      user = block;
    }

    if (
      block.kind === "assistant_text" &&
      block.text.trim() !== "" &&
      (agent === null || block.ordinal > agent.ordinal)
    ) {
      agent = block;
    }
  }

  return { user: user?.text ?? null, agent: agent?.text ?? null };
}

/* a peek with a draft outlives deck eviction */
export function peekedRow(
  cards: readonly ChatRow[],
  shelf: readonly ChatRow[],
  peek: PeekState,
  selected: string | null,
): ChatRow | undefined {
  if (peek.kind === "closed" || peek.id === selected) {
    return undefined;
  }

  const card = cards.find((row) => row.id === peek.id);

  if (card !== undefined || peek.kind !== "open" || !peek.draft) {
    return card;
  }

  return shelf.find((row) => row.id === peek.id);
}
