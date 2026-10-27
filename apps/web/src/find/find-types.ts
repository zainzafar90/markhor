import { NO_MATCHES, type MatchList, type MatchRef, type ViewportStart } from "./find-matches.ts";

/* searching: loaded is the count in loaded rows while the server counts */
/* loaded-only: the server is unreachable, loaded rows only */
export type FindStatus =
  | { kind: "empty" }
  | { kind: "searching"; loaded: number }
  | { kind: "ready" }
  | { kind: "loaded-only"; message: string }
  | { kind: "rejected"; message: string };

export type FindView = {
  open: boolean;
  query: string;
  /* the pasted query was over the limit */
  cut: boolean;
  status: FindStatus;
  list: MatchList;
  truncated: boolean;
  current: MatchRef | null;
  index: number | null;
  /* current was reached by a step, not typing */
  shown: boolean;
};

/* token changes on every step, so a repeat still reveals */
export type FindTarget = MatchRef & { token: number };

export type FindStore = {
  view(): FindView;
  target(): FindTarget | null;
  pattern(): RegExp | null;
  subscribe(listener: () => void): () => void;
  open(): void;
  close(): void;
  setQuery(raw: string): void;
  step(delta: 1 | -1): void;
  /* the block is gone from the server */
  drop(ordinal: number): void;
  setViewportStart(read: () => ViewportStart | null): void;
  dispose(): void;
};

export const CLOSED: FindView = {
  open: false,
  query: "",
  cut: false,
  status: { kind: "empty" },
  list: NO_MATCHES,
  truncated: false,
  current: null,
  index: null,
  shown: false,
};

/* a new query shows no old matches while the server counts */
export const SEARCHING: Partial<FindView> = {
  status: { kind: "searching", loaded: 0 },
  list: NO_MATCHES,
  truncated: false,
  current: null,
  shown: false,
};
