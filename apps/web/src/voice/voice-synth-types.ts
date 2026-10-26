export type SynthFailure = { message: string };

export type SpeakEvents = {
  onEnd(): void;
  onError(failure: SynthFailure): void;
};

export type SpeakHandle = {
  pause(): void;
  resume(): void;
  /* a cancelled piece never reports an end or an error */
  cancel(): void;
};

export type Availability = { kind: "ready" } | { kind: "none"; message: string };

/* on-device speech only: the app's macOS voice, or a local browser voice */
export type Synthesizer = {
  kind: "desktop" | "browser" | "mock";
  availability(): Availability;
  /* voices can arrive after the page loads */
  subscribe(listener: () => void): () => void;
  speak(text: string, rate: number, events: SpeakEvents): SpeakHandle;
};
