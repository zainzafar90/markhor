export type ChatActionState =
  | { kind: "idle" }
  | { kind: "working" }
  | { kind: "failed"; message: string };
