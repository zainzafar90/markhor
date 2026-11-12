export type OlderState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; message: string };

/* history: an older window; live events wait */
export type TranscriptWindow = "latest" | "history";

/* syncing: cached snapshot shows during server load */
export type TranscriptPhase =
  | { kind: "loading" }
  | { kind: "syncing" }
  | { kind: "ready"; hasOlder: boolean; older: OlderState; window: TranscriptWindow }
  | { kind: "error"; message: string };

/* the live window has put `seq` on screen */
export function shownThrough(phase: TranscriptPhase, appliedSeq: number, seq: number): boolean {
  return phase.kind === "ready" && phase.window === "latest" && appliedSeq >= seq;
}

export type JumpTarget = { blockId: string; ordinal: number };

export type LoadAroundResult = "applied" | "missing" | "superseded" | "failed";

/* the jump page ends 50 past the hit */
export const JUMP_AFTER = 50;
