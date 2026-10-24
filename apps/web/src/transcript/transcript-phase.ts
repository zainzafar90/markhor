export type OlderState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; message: string };

export type TranscriptPhase =
  | { kind: "loading" }
  | { kind: "ready"; hasOlder: boolean; older: OlderState }
  | { kind: "error"; message: string };
