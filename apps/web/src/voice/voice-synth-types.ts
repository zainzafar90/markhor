export type SynthFailure = { message: string };

export type SpeakEvents = {
  onEnd(): void;
  onError(failure: SynthFailure): void;
};

export type SpeakHandle = {
  pause(): void;
  resume(): void;
  /* cancelled pieces never report end or error */
  cancel(): void;
};

export type Availability = { kind: "ready" } | { kind: "none"; message: string };

/* on-device speech only */
export type Synthesizer = {
  kind: "desktop" | "browser" | "mock";
  availability(): Availability;
  /* voices can arrive after the page loads */
  subscribe(listener: () => void): () => void;
  speak(text: string, rate: number, events: SpeakEvents): SpeakHandle;
};
