export type OlderState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; message: string };

/* history: an older window; live events wait */
export type TranscriptWindow = "latest" | "history";

/* Cached snapshots stay syncing until server confirmation. */
export type TranscriptPhase =
  | { kind: "loading" }
  | { kind: "syncing" }
  | { kind: "ready"; hasOlder: boolean; older: OlderState; window: TranscriptWindow }
  | { kind: "error"; message: string };

export type JumpTarget = { blockId: string; ordinal: number };

export type LoadAroundResult = "applied" | "missing" | "superseded" | "failed";

/* the jump page ends 50 past the hit */
export const JUMP_AFTER = 50;
