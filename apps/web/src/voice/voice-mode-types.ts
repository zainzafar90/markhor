import type { Notice } from "../dictation/dictation-notice.ts";
import type { Recognizer } from "../dictation/dictation-recognizer.ts";
import type { Snapshot } from "../dictation/dictation-take.ts";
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

export type EndReason = "user" | "hidden" | "left" | "idle";

export type ToneKind = "listening" | "sent" | "reply";

export type Clock = {
  now(): number;
  later(fn: () => void, ms: number): () => void;
  every(fn: () => void, ms: number): () => void;
};

export type SendOutcome = { kind: "sent" } | { kind: "failed"; message: string };

export type SpeakOutcome = { kind: "ended" } | { kind: "failed"; message: string };

/* the chat's run state, read-only */
export type RunSource = {
  activeRunId(): string | null;
  /* an approval or a question waits */
  awaiting(): boolean;
  subscribe(listener: () => void): () => void;
};

export type VoiceDeps = Clock & {
  /* why voice mode cannot start here, or null */
  block(): string | null;
  recognizer(): Recognizer | null;
  language(): string | null;
  silenceMs(): number;
  runs: RunSource;
  /* a plain message, queued behind a run that is going */
  send(text: string): SendOutcome;
  /* words go to the composer instead of sending */
  keep(text: string): void;
  online(): boolean;
  /* the reply to read, already capped */
  reply(runId: string): Promise<Segment[]>;
  /* the returned function cancels; done never runs after that */
  say(lines: readonly Segment[], done: (outcome: SpeakOutcome) => void): () => void;
  tone(kind: ToneKind): void;
  /* null when dictation holds the microphone */
  claim(): (() => void) | null;
  /* keeps the screen awake; returns the release */
  hold(): () => void;
};

export type VoiceController = {
  get(): VoiceState;
  subscribe(listener: () => void): () => void;
  start(): void;
  /* the shortcut: its meaning depends on the phase */
  press(): void;
  /* a tap while listening: that is the end of speech */
  finishSpeaking(): void;
  /* a tap on the words in the edit window */
  edit(): void;
  /* a tap while the reply is read */
  interrupt(): void;
  listenAgain(): void;
  end(reason: EndReason): void;
  dismiss(): void;
};
