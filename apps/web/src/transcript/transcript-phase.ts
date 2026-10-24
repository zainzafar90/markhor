export type OlderState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; message: string };

/* history: an older window; live events wait */
export type TranscriptWindow = "latest" | "history";

export type TranscriptPhase =
  | { kind: "loading" }
  | { kind: "ready"; hasOlder: boolean; older: OlderState; window: TranscriptWindow }
  | { kind: "error"; message: string };

export type JumpTarget = { blockId: string; ordinal: number };

/* the jump page ends 50 blocks after the hit */
export const JUMP_AFTER = 50;
