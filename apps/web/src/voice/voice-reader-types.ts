import type { Segment } from "./voice-speakable.ts";
import type { Synthesizer } from "./voice-synth-types.ts";

/* the reply being read: one run of one chat */
export type ReadOwner = { conversationId: string; runId: string };

export type ReadState =
  | { kind: "idle" }
  | {
      kind: "reading";
      phase: "speaking" | "paused";
      owner: ReadOwner;
      index: number;
      total: number;
      segment: Segment;
    }
  | { kind: "failed"; owner: ReadOwner; message: string };

export type ReaderEnv = {
  /* null where the device has no synthesizer */
  synth(): Synthesizer | null;
  rate(): number;
};

export type Reader = {
  state(): ReadState;
  subscribe(listener: () => void): () => void;
  waitFor(closed: Promise<boolean>): void;
  start(owner: ReadOwner, segments: readonly Segment[]): void;
  /* the reply could not be made ready to read */
  fail(owner: ReadOwner, message: string): void;
  pause(): void;
  resume(): void;
  next(): void;
  stop(): void;
  restartAtNewSpeed(): void;
};
