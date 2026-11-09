import type { Notice } from "../dictation/dictation-notice.ts";
import type { Recognizer } from "../dictation/dictation-recognizer.ts";
import type { Snapshot } from "../dictation/dictation-take.ts";
import type { Reader } from "./voice-reader-types.ts";
import type { Segment } from "./voice-speakable.ts";

export type VoiceView =
  | { phase: "off" }
  | { phase: "starting" }
  | { phase: "listening"; shown: Snapshot }
  | { phase: "finishing" }
  | { phase: "confirming"; text: string }
  | { phase: "waiting"; queued: boolean }
  | { phase: "preparing" }
  | { phase: "speaking" }
  | { phase: "paused" };

export type VoicePhase = VoiceView["phase"];

export type VoiceState = { view: VoiceView; notice: Notice | null };

export type EndReason = "user" | "hidden" | "left" | "idle" | "consent";

export type ToneKind = "listening" | "sent" | "reply";

export type Clock = {
  now(): number;
  later(fn: () => void, ms: number): () => void;
  every(fn: () => void, ms: number): () => void;
};

export type SendOutcome = { kind: "sent" } | { kind: "failed"; message: string };

export type SpeakOutcome = { kind: "ended" } | { kind: "failed"; message: string };

type RunSource = {
  activeRunId(): string | null;
  awaiting(): boolean;
  subscribe(listener: () => void): () => void;
};

export type VoiceDeps = Clock & {
  block(): string | null;
  recognizer(): Recognizer | null;
  language(): string | null;
  silenceMs(): number;
  runs: RunSource;
  reading: Reader;
  send(text: string): SendOutcome;
  keep(text: string): void;
  online(): boolean;
  reply(runId: string): Promise<Segment[]>;
  /* done never runs after cancel */
  say(lines: readonly Segment[], done: (outcome: SpeakOutcome) => void): () => void;
  /* done runs after the tone; returns cancel */
  tone(kind: ToneKind, done?: () => void): () => void;
  /* null when dictation holds the mic */
  claim(): (() => void) | null;
  hold(): () => void;
};

export type VoiceController = {
  get(): VoiceState;
  subscribe(listener: () => void): () => void;
  start(): void;
  press(): void;
  finishSpeaking(): void;
  edit(): void;
  interrupt(): void;
  listenAgain(): void;
  /* recheck ends session if recognizer disallowed */
  recheck(): void;
  end(reason: EndReason): void;
  dismiss(): void;
};
