import type { Notice } from "./dictation-notice.ts";
import type { Recognizer } from "./dictation-recognizer.ts";
import type { PressSource, Snapshot } from "./dictation-take.ts";

export type Mode = "hold" | "toggle";

export type TakeView =
  | { phase: "idle" }
  | { phase: "starting" }
  | { phase: "listening"; mode: Mode; shown: Snapshot; left: number | null }
  | { phase: "finishing" };

/* inserted: the words that landed */
export type TakeState = { view: TakeView; notice: Notice | null; inserted: string | null };

export type TakeDeps<C> = {
  recognizer(): Recognizer | null;
  language(): string | null;
  /* the draft and caret when the take begins */
  begin(): C;
  /* inserts words; returns a note or null */
  finish(done: { text: string; context: C }): Notice | null;
  now(): number;
  later(fn: () => void, ms: number): () => void;
  every(fn: () => void, ms: number): () => void;
  foreground(): boolean;
};

export type TakeController = {
  get(): TakeState;
  subscribe(listener: () => void): () => void;
  press(source: PressSource): void;
  release(source: PressSource): void;
  cancelHold(source: PressSource): void;
  toggle(): void;
  stop(): void;
  hide(): void;
  cancel(): void;
  dismiss(): void;
  /* stops, and the words still land */
  dispose(): void;
};
